//! Out-of-sandbox network relay for Deep-mode shielded children.
//!
//! When `bwrap` runs a builder child with `--unshare-net`, the child has no direct network access
//! (neither host loopback TCP nor host abstract Unix sockets). The only outbound path is an
//! HTTP/1.1 (`CONNECT` and absolute-URI HTTP) proxy relay running on the host side of the sandbox,
//! reached exclusively through a Unix domain socket mounted inside the sandbox at
//! [`SANDBOX_SOCKET_PATH`].
//!
//! Connections are rejected (`403 Forbidden`) unless the target host and port are explicitly on
//! [`RelayPolicy`]'s allowlist and, after DNS resolution on the host, the peer IP is public
//! (loopback, link-local, unspecified, multicast and private ranges are blocked unless a test
//! policy enables loopback overrides).

use craft_anything_evidence::ToolError;
use std::ffi::{OsStr, OsString};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Path inside the sandbox where the host relay's Unix socket is mounted.
pub const SANDBOX_SOCKET_PATH: &str = "/run/craft-anything-relay/relay.sock";

/// Environment variable exposed inside the sandbox pointing at [`SANDBOX_SOCKET_PATH`].
pub const PROXY_SOCKET_ENV: &str = "CRAFT_ANYTHING_PROXY_SOCKET";

/// Default HTTPS API and auth hosts required by Deep-mode builder CLIs (see proxy inventory).
pub const DEFAULT_ALLOWED_HOSTS: &[&str] = &[
    // Anthropic / Claude Code
    "api.anthropic.com",
    "claude.ai",
    "console.anthropic.com",
    "platform.claude.com",
    // OpenAI / Codex
    "api.openai.com",
    "auth.openai.com",
    "chatgpt.com",
    // Google / Gemini CLI / Antigravity
    "accounts.google.com",
    "cloudcode-pa.googleapis.com",
    "daily-cloudcode-pa.sandbox.googleapis.com",
    "generativelanguage.googleapis.com",
    "oauth2.googleapis.com",
    // GitHub / Copilot CLI
    "api.business.githubcopilot.com",
    "api.enterprise.githubcopilot.com",
    "api.github.com",
    "api.individual.githubcopilot.com",
    "copilot-proxy.githubusercontent.com",
    "github.com",
    // xAI / Grok Build
    "accounts.x.ai",
    "api.x.ai",
    // OpenCode
    "models.dev",
    "opencode.ai",
    // DeepSeek / DeepSeek Harness
    "api.deepseek.com",
    // Moonshot / Kimi Code
    "api.moonshot.ai",
    "api.moonshot.cn",
    "auth.moonshot.ai",
    // Devin
    "api.devin.ai",
    "app.devin.ai",
    // OpenRouter (Aider / OpenCode / Hermes / Maki / dsh)
    "openrouter.ai",
    // Zhipu / Z.ai / ZCode
    "api.z.ai",
    "open.bigmodel.cn",
    // Alibaba / Qwen Code
    "dashscope-intl.aliyuncs.com",
    "dashscope.aliyuncs.com",
];

const DEFAULT_ALLOWED_PORTS: &[u16] = &[443];
const MAX_CONNECTIONS: usize = 64;
const MAX_HEAD_BYTES: usize = 16 * 1024;
const REQUEST_READ_TIMEOUT: Duration = Duration::from_secs(5);
const UPSTREAM_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const ACCEPT_POLL_INTERVAL: Duration = Duration::from_millis(15);

/// Host/port allowlist and IP filtering policy enforced by [`NetworkRelay`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelayPolicy {
    allowed_hosts: Vec<String>,
    allowed_ports: Vec<u16>,
    allow_loopback: bool,
    overrides: Vec<(String, u16, SocketAddr)>,
}

impl RelayPolicy {
    /// Default Deep-mode policy: HTTPS (port 443) only, to the curated builder CLI API/auth hosts,
    /// blocking loopback, private and link-local IPs.
    pub fn default_for_deep() -> Self {
        Self::allow_only(DEFAULT_ALLOWED_HOSTS, DEFAULT_ALLOWED_PORTS)
    }

    /// Allow only the listed hostnames and TCP ports, blocking loopback/private destination IPs.
    pub fn allow_only(hosts: &[&str], ports: &[u16]) -> Self {
        let mut allowed_hosts: Vec<String> = hosts.iter().filter_map(|h| normalize_host(h)).collect();
        allowed_hosts.sort();
        allowed_hosts.dedup();
        let mut allowed_ports: Vec<u16> = ports.iter().copied().filter(|p| *p != 0).collect();
        allowed_ports.sort_unstable();
        allowed_ports.dedup();
        RelayPolicy { allowed_hosts, allowed_ports, allow_loopback: false, overrides: Vec::new() }
    }

    /// Map `(host, port)` to a concrete socket address (used by tests to stay offline against a
    /// local stand-in server). Loopback targets are permitted only for overridden test targets or
    /// when [`Self::with_loopback`] is enabled.
    pub fn with_override(mut self, host: &str, port: u16, addr: SocketAddr) -> Self {
        if let Some(norm) = normalize_host(host)
            && port != 0
        {
            self.overrides.push((norm, port, addr));
        }
        self
    }

    /// Whether resolved loopback targets are allowed (off by default; tests enable it for local
    /// stand-in servers).
    pub fn with_loopback(mut self, allow: bool) -> Self {
        self.allow_loopback = allow;
        self
    }

    /// Whether `host` and `port` are on the allowlist.
    pub fn allows_host_port(&self, host: &str, port: u16) -> bool {
        let Some(norm) = normalize_host(host) else { return false };
        port != 0 && self.allowed_ports.contains(&port) && self.allowed_hosts.iter().any(|allowed| allowed == &norm)
    }

    fn override_for(&self, host: &str, port: u16) -> Option<SocketAddr> {
        let norm = normalize_host(host)?;
        self.overrides.iter().find(|(h, p, _)| *h == norm && *p == port).map(|(_, _, addr)| *addr)
    }
}

impl Default for RelayPolicy {
    fn default() -> Self {
        Self::default_for_deep()
    }
}

/// Private owner-only directory for the relay socket, removed on drop.
#[cfg(unix)]
#[derive(Debug)]
struct PrivateDir(PathBuf);

#[cfg(unix)]
impl PrivateDir {
    fn create(base: &Path) -> Result<Self, ToolError> {
        use std::os::unix::fs::DirBuilderExt;
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let pid = std::process::id();
        for _ in 0..32 {
            let n = SEQ.fetch_add(1, Ordering::Relaxed);
            let path = base.join(format!("ca-r-{pid}-{n}"));
            let mut builder = std::fs::DirBuilder::new();
            builder.mode(0o700);
            match builder.create(&path) {
                Ok(()) => return Ok(PrivateDir(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(relay_unavailable(&format!("the network relay runtime folder in {} could not be created: {e}", base.display()))),
            }
        }
        Err(relay_unavailable(&format!("the network relay runtime folder in {} could not be created cleanly.", base.display())))
    }
}

#[cfg(unix)]
impl Drop for PrivateDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Out-of-sandbox relay listener running on a host thread and accepting connections on a Unix
/// socket mounted into the sandbox.
#[derive(Debug)]
pub struct NetworkRelay {
    socket_path: PathBuf,
    policy: RelayPolicy,
    #[cfg(unix)]
    _dir: Option<PrivateDir>,
    stop: Arc<AtomicBool>,
    alive: Arc<AtomicBool>,
    accept_thread: Option<JoinHandle<()>>,
}

impl NetworkRelay {
    /// Start the relay in a private owner-only runtime folder and verify it is accepting.
    #[cfg(unix)]
    pub fn start(policy: RelayPolicy) -> Result<Self, ToolError> {
        let base = relay_temp_root();
        let dir = PrivateDir::create(&base)?;
        let socket_path = dir.0.join("s");
        Self::start_at(socket_path, Some(dir), policy)
    }

    /// Start the relay inside a caller-supplied folder (tests pass an unusable path to prove the
    /// fail-closed startup check).
    #[cfg(unix)]
    pub fn start_in(dir: &Path, policy: RelayPolicy) -> Result<Self, ToolError> {
        if !dir.is_dir() {
            return Err(relay_unavailable(&format!("the network relay folder {} does not exist.", dir.display())));
        }
        Self::start_at(dir.join("s"), None, policy)
    }

    #[cfg(not(unix))]
    pub fn start(_policy: RelayPolicy) -> Result<Self, ToolError> {
        Err(relay_unavailable(&format!("{} has no Unix-socket network relay.", std::env::consts::OS)))
    }

    #[cfg(not(unix))]
    pub fn start_in(_dir: &Path, policy: RelayPolicy) -> Result<Self, ToolError> {
        Self::start(policy)
    }

    #[cfg(unix)]
    fn start_at(socket_path: PathBuf, dir: Option<PrivateDir>, policy: RelayPolicy) -> Result<Self, ToolError> {
        use std::os::unix::fs::PermissionsExt;
        use std::os::unix::net::UnixListener;

        let listener = UnixListener::bind(&socket_path)
            .map_err(|e| relay_unavailable(&format!("the network relay socket at {} could not be bound: {e}", socket_path.display())))?;
        std::fs::set_permissions(&socket_path, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| relay_unavailable(&format!("permissions on relay socket {} could not be tightened: {e}", socket_path.display())))?;
        listener.set_nonblocking(true).map_err(|e| relay_unavailable(&format!("the network relay listener could not be configured: {e}")))?;

        let stop = Arc::new(AtomicBool::new(false));
        let alive = Arc::new(AtomicBool::new(false));
        let active = Arc::new(AtomicUsize::new(0));
        let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel(1);
        let thread_policy = policy.clone();
        let thread_stop = stop.clone();
        let thread_alive = alive.clone();

        let accept_thread = std::thread::Builder::new()
            .name("sandbox-relay".into())
            .spawn(move || {
                struct AliveGuard(Arc<AtomicBool>);
                impl Drop for AliveGuard {
                    fn drop(&mut self) {
                        self.0.store(false, Ordering::SeqCst);
                    }
                }
                thread_alive.store(true, Ordering::SeqCst);
                let _guard = AliveGuard(thread_alive);
                let _ = ready_tx.send(());
                accept_loop(&listener, &thread_policy, &thread_stop, &active);
            })
            .map_err(|e| relay_unavailable(&format!("the network relay thread could not start: {e}")))?;

        if ready_rx.recv_timeout(Duration::from_secs(2)).is_err() {
            stop.store(true, Ordering::SeqCst);
            let _ = accept_thread.join();
            return Err(relay_unavailable("the network relay thread did not become ready in time."));
        }

        let relay = NetworkRelay { socket_path, policy, _dir: dir, stop, alive, accept_thread: Some(accept_thread) };
        if let Err(why) = relay.check_accessible() {
            return Err(relay_unavailable(&why));
        }
        Ok(relay)
    }

    /// Host path to the relay's Unix socket.
    pub fn socket_path(&self) -> &Path {
        &self.socket_path
    }

    /// Allowlist policy enforced by this relay.
    pub fn policy(&self) -> &RelayPolicy {
        &self.policy
    }

    /// Whether the relay's accept loop is currently running.
    pub fn is_alive(&self) -> bool {
        self.alive.load(Ordering::SeqCst) && !self.stop.load(Ordering::SeqCst)
    }

    /// Verify the relay thread is running and its Unix socket accepts connections.
    pub fn check_accessible(&self) -> Result<(), String> {
        if !self.is_alive() {
            return Err("the network relay is not running.".to_owned());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::FileTypeExt;
            use std::os::unix::net::UnixStream;
            let meta = std::fs::symlink_metadata(&self.socket_path)
                .map_err(|e| format!("the network relay socket at {} is missing: {e}", self.socket_path.display()))?;
            if !meta.file_type().is_socket() {
                return Err(format!("the network relay path {} is not a Unix socket.", self.socket_path.display()));
            }
            UnixStream::connect(&self.socket_path)
                .map_err(|e| format!("the network relay socket at {} refused a probe connection: {e}", self.socket_path.display()))?;
            Ok(())
        }
        #[cfg(not(unix))]
        {
            Err("the network relay is unavailable on this platform.".to_owned())
        }
    }

    /// Stop the relay thread and remove its socket file (used by Drop and fail-closed tests).
    pub fn shutdown(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.accept_thread.take() {
            let _ = thread.join();
        }
        self.alive.store(false, Ordering::SeqCst);
        let _ = std::fs::remove_file(&self.socket_path);
    }
}

impl Drop for NetworkRelay {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn relay_unavailable(why: &str) -> ToolError {
    ToolError::unavailable(format!("Deep mode cannot start programs for the builder: {why}"))
        .with_remediation("Check that local temporary folders allow creating Unix domain sockets, or turn Deep mode off.")
}

#[cfg(unix)]
fn relay_temp_root() -> PathBuf {
    // Prefer `$XDG_RUNTIME_DIR` when short enough: the sandbox hides it (and `/run`) via `--tmpfs`,
    // so concurrent runs' relay sockets never remain visible inside other sandboxes.
    if let Some(xdg) = std::env::var_os("XDG_RUNTIME_DIR").filter(|v| !v.is_empty()).map(PathBuf::from)
        && xdg.is_dir()
        && xdg.as_os_str().len() <= 72
    {
        return xdg;
    }
    let preferred = std::env::temp_dir();
    // Linux limits AF_UNIX sun_path to 108 bytes; keep the root short enough for `<root>/ca-r-<pid>-<n>/s`.
    if preferred.as_os_str().len() <= 72 { preferred } else { PathBuf::from("/tmp") }
}

#[cfg(unix)]
struct OpenConnection(Arc<AtomicUsize>);

#[cfg(unix)]
impl Drop for OpenConnection {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

#[cfg(unix)]
fn accept_loop(listener: &std::os::unix::net::UnixListener, policy: &RelayPolicy, stop: &AtomicBool, active: &Arc<AtomicUsize>) {
    while !stop.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, _)) => {
                if active.load(Ordering::SeqCst) >= MAX_CONNECTIONS {
                    let mut s = stream;
                    let _ = write_http_response(&mut s, b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    continue;
                }
                active.fetch_add(1, Ordering::SeqCst);
                let conn = OpenConnection(active.clone());
                let policy = policy.clone();
                let spawned = std::thread::Builder::new().name("sandbox-relay-conn".into()).spawn(move || {
                    let _conn = conn;
                    handle_client(stream, &policy);
                });
                if spawned.is_err() {
                    // `conn` drops on this branch if spawn fails, decrementing `active`.
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(ACCEPT_POLL_INTERVAL),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => std::thread::sleep(ACCEPT_POLL_INTERVAL),
        }
    }
}

#[cfg(unix)]
fn handle_client(mut client: std::os::unix::net::UnixStream, policy: &RelayPolicy) {
    use std::io::{Read, Write};

    if client.set_nonblocking(false).is_err() {
        return;
    }
    let Some((head, leftover)) = read_head(&mut client) else {
        return;
    };
    let Ok(head_text) = std::str::from_utf8(&head) else {
        let _ = write_http_response(&mut client, b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    };
    let mut lines = head_text.split("\r\n");
    let Some(request_line) = lines.next() else {
        let _ = write_http_response(&mut client, b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    };
    let mut parts = request_line.split_whitespace();
    let (Some(method), Some(target), Some(version), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
        let _ = write_http_response(&mut client, b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    };
    if !matches!(version, "HTTP/1.1" | "HTTP/1.0") {
        let _ = write_http_response(&mut client, b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        return;
    }

    if method.eq_ignore_ascii_case("CONNECT") {
        let Some((host, port)) = parse_connect_target(target) else {
            let _ = write_http_response(&mut client, b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            return;
        };
        if !policy.allows_host_port(&host, port) {
            let _ = write_http_response(&mut client, b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            return;
        }
        let mut upstream = match connect_upstream(policy, &host, port) {
            Ok(s) => s,
            Err(UpstreamError::Forbidden) => {
                let _ = write_http_response(&mut client, b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                return;
            }
            Err(UpstreamError::ConnectFailed) => {
                let _ = write_http_response(&mut client, b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                return;
            }
        };
        if write_http_response(&mut client, b"HTTP/1.1 200 Connection Established\r\n\r\n").is_err() {
            return;
        }
        if !leftover.is_empty() && upstream.write_all(&leftover).is_err() {
            return;
        }
        relay_bidirectional(client, upstream);
        return;
    }

    if is_http_method(method) {
        let Some((host, port, origin_path)) = parse_http_proxy_target(target) else {
            let _ = write_http_response(&mut client, b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            return;
        };
        if !policy.allows_host_port(&host, port) {
            let _ = write_http_response(&mut client, b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            return;
        }
        let mut upstream = match connect_upstream(policy, &host, port) {
            Ok(s) => s,
            Err(UpstreamError::Forbidden) => {
                let _ = write_http_response(&mut client, b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                return;
            }
            Err(UpstreamError::ConnectFailed) => {
                let _ = write_http_response(&mut client, b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                return;
            }
        };
        let mut forwarded = format!("{method} {origin_path} {version}\r\n");
        for header in lines {
            if header.is_empty() {
                break;
            }
            let lower = header.split(':').next().unwrap_or_default().trim().to_ascii_lowercase();
            if matches!(lower.as_str(), "proxy-connection" | "proxy-authorization") {
                continue;
            }
            forwarded.push_str(header);
            forwarded.push_str("\r\n");
        }
        forwarded.push_str("\r\n");
        if upstream.write_all(forwarded.as_bytes()).is_err() {
            return;
        }
        if !leftover.is_empty() && upstream.write_all(&leftover).is_err() {
            return;
        }
        let _ = client.set_read_timeout(None);
        let _ = client.set_write_timeout(None);
        relay_bidirectional(client, upstream);
        return;
    }

    let _ = write_http_response(&mut client, b"HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    let _ = client.take(0);
}

#[cfg(unix)]
fn read_head(client: &mut std::os::unix::net::UnixStream) -> Option<(Vec<u8>, Vec<u8>)> {
    use std::io::Read;

    let deadline = Instant::now() + REQUEST_READ_TIMEOUT;
    let mut buf = Vec::with_capacity(1024);
    let mut chunk = [0u8; 1024];
    loop {
        if let Some(end) = find_head_end(&buf) {
            let leftover = buf.split_off(end);
            return Some((buf, leftover));
        }
        if buf.len() >= MAX_HEAD_BYTES {
            let _ = write_http_response(client, b"HTTP/1.1 431 Request Header Fields Too Large\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            return None;
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() || client.set_read_timeout(Some(left)).is_err() {
            return None;
        }
        match client.read(&mut chunk) {
            Ok(0) => return None,
            Ok(n) => {
                let take = n.min(MAX_HEAD_BYTES.saturating_sub(buf.len()));
                if let Some(slice) = chunk.get(..take) {
                    buf.extend_from_slice(slice);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return None,
        }
    }
}

fn find_head_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n").map(|pos| pos + 4)
}

#[cfg(unix)]
fn write_http_response(stream: &mut std::os::unix::net::UnixStream, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let _ = stream.set_write_timeout(Some(REQUEST_READ_TIMEOUT));
    stream.write_all(bytes)?;
    stream.flush()
}

#[cfg(unix)]
trait BidirectionalStream: std::io::Read + std::io::Write + Send + 'static {
    fn try_clone_stream(&self) -> std::io::Result<Self>
    where
        Self: Sized;
    fn shutdown_write(&self);
}

#[cfg(unix)]
impl BidirectionalStream for TcpStream {
    fn try_clone_stream(&self) -> std::io::Result<Self> {
        self.try_clone()
    }

    fn shutdown_write(&self) {
        let _ = self.shutdown(std::net::Shutdown::Write);
    }
}

#[cfg(unix)]
impl BidirectionalStream for std::os::unix::net::UnixStream {
    fn try_clone_stream(&self) -> std::io::Result<Self> {
        self.try_clone()
    }

    fn shutdown_write(&self) {
        let _ = self.shutdown(std::net::Shutdown::Write);
    }
}

#[cfg(unix)]
fn copy_bidirectional<A: BidirectionalStream, B: BidirectionalStream>(a: A, b: B, thread_name: &str) {
    let (Ok(mut a_r), Ok(mut b_w)) = (a.try_clone_stream(), b.try_clone_stream()) else {
        return;
    };
    let (mut a_w, mut b_r) = (a, b);

    let forward = std::thread::Builder::new().name(thread_name.into()).spawn(move || {
        let _ = std::io::copy(&mut a_r, &mut b_w);
        b_w.shutdown_write();
    });
    let _ = std::io::copy(&mut b_r, &mut a_w);
    a_w.shutdown_write();
    if let Ok(handle) = forward {
        let _ = handle.join();
    }
}

#[cfg(unix)]
fn relay_bidirectional(client: std::os::unix::net::UnixStream, upstream: TcpStream) {
    let _ = client.set_read_timeout(None);
    let _ = client.set_write_timeout(None);
    let _ = upstream.set_read_timeout(None);
    let _ = upstream.set_write_timeout(None);
    let _ = upstream.set_nodelay(true);
    copy_bidirectional(client, upstream, "relay-c2u");
}

/// Resolve the relay Unix socket path from [`PROXY_SOCKET_ENV`], falling back to
/// [`SANDBOX_SOCKET_PATH`].
pub fn proxy_socket_from_env() -> PathBuf {
    std::env::var_os(PROXY_SOCKET_ENV).filter(|v| !v.is_empty()).map_or_else(|| PathBuf::from(SANDBOX_SOCKET_PATH), PathBuf::from)
}

/// In-sandbox TCP loopback listener that bridges `127.0.0.1:<port>` HTTP/CONNECT proxy traffic to
/// the host relay's mounted Unix domain socket.
#[derive(Debug)]
pub struct LoopbackProxy {
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
    accept_thread: Option<JoinHandle<()>>,
}

impl LoopbackProxy {
    /// Start listening on `127.0.0.1:0` and forwarding every connection to `socket_path`.
    #[cfg(unix)]
    pub fn start(socket_path: &Path) -> Result<Self, ToolError> {
        let listener =
            TcpListener::bind("127.0.0.1:0").map_err(|e| relay_unavailable(&format!("the in-sandbox loopback proxy could not bind 127.0.0.1:0: {e}")))?;
        let addr = listener.local_addr().map_err(|e| relay_unavailable(&format!("the in-sandbox loopback proxy address could not be read: {e}")))?;
        listener.set_nonblocking(true).map_err(|e| relay_unavailable(&format!("the in-sandbox loopback proxy listener could not be configured: {e}")))?;

        let stop = Arc::new(AtomicBool::new(false));
        let active = Arc::new(AtomicUsize::new(0));
        let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel(1);
        let thread_stop = stop.clone();
        let socket_path = socket_path.to_path_buf();

        let accept_thread = std::thread::Builder::new()
            .name("sandbox-loopback-proxy".into())
            .spawn(move || {
                let _ = ready_tx.send(());
                loopback_accept_loop(&listener, &socket_path, &thread_stop, &active);
            })
            .map_err(|e| relay_unavailable(&format!("the in-sandbox loopback proxy thread could not start: {e}")))?;

        if ready_rx.recv_timeout(Duration::from_secs(2)).is_err() {
            stop.store(true, Ordering::SeqCst);
            let _ = accept_thread.join();
            return Err(relay_unavailable("the in-sandbox loopback proxy thread did not become ready in time."));
        }

        Ok(LoopbackProxy { addr, stop, accept_thread: Some(accept_thread) })
    }

    #[cfg(not(unix))]
    pub fn start(_socket_path: &Path) -> Result<Self, ToolError> {
        Err(relay_unavailable(&format!("{} has no Unix-socket network relay.", std::env::consts::OS)))
    }

    /// Loopback TCP address (`127.0.0.1:<port>`) bound inside the current network namespace.
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// Proxy URL (`http://127.0.0.1:<port>`) suitable for `HTTPS_PROXY` and `HTTP_PROXY`.
    pub fn proxy_url(&self) -> String {
        format!("http://{}", self.addr)
    }

    /// Stop the loopback proxy listener thread.
    pub fn shutdown(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.accept_thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for LoopbackProxy {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(unix)]
fn loopback_accept_loop(listener: &TcpListener, socket_path: &Path, stop: &AtomicBool, active: &Arc<AtomicUsize>) {
    use std::io::Write;
    use std::os::unix::net::UnixStream;

    while !stop.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((mut stream, _)) => {
                if active.load(Ordering::SeqCst) >= MAX_CONNECTIONS {
                    let _ = stream.set_write_timeout(Some(REQUEST_READ_TIMEOUT));
                    let _ = stream.write_all(b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    continue;
                }
                active.fetch_add(1, Ordering::SeqCst);
                let conn = OpenConnection(active.clone());
                let sock = socket_path.to_path_buf();
                let spawned = std::thread::Builder::new().name("sandbox-loopback-conn".into()).spawn(move || {
                    let _conn = conn;
                    if stream.set_nonblocking(false).is_err() {
                        return;
                    }
                    let _ = stream.set_nodelay(true);
                    match UnixStream::connect(&sock) {
                        Ok(unix) => {
                            let _ = stream.set_read_timeout(None);
                            let _ = stream.set_write_timeout(None);
                            let _ = unix.set_read_timeout(None);
                            let _ = unix.set_write_timeout(None);
                            copy_bidirectional(stream, unix, "bridge-t2u");
                        }
                        Err(_) => {
                            let _ = stream.set_write_timeout(Some(REQUEST_READ_TIMEOUT));
                            let _ = stream.write_all(b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                        }
                    }
                });
                if spawned.is_err() {
                    // `conn` drops on this branch if spawn fails, decrementing `active`.
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(ACCEPT_POLL_INTERVAL),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => std::thread::sleep(ACCEPT_POLL_INTERVAL),
        }
    }
}

/// Start [`LoopbackProxy`] against `socket_path` and run `program` with `HTTPS_PROXY`,
/// `HTTP_PROXY`, `https_proxy` and `http_proxy` set to the ephemeral `http://127.0.0.1:<port>`
/// bridge. Returns the child's exit code.
pub fn exec_through_loopback_proxy(socket_path: &Path, program: &OsStr, args: &[OsString]) -> Result<i32, ToolError> {
    let proxy = LoopbackProxy::start(socket_path)?;
    let url = proxy.proxy_url();
    let mut cmd = std::process::Command::new(program);
    cmd.args(args)
        .env("HTTPS_PROXY", &url)
        .env("HTTP_PROXY", &url)
        .env("https_proxy", &url)
        .env("http_proxy", &url)
        .env_remove("ALL_PROXY")
        .env_remove("all_proxy")
        .stdin(std::process::Stdio::inherit())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit());
    let status = cmd.status().map_err(|e| ToolError::io(format!("run {}", program.to_string_lossy()), e))?;
    drop(proxy);
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        Ok(status.code().or_else(|| status.signal().map(|s| 128 + s)).unwrap_or(1))
    }
    #[cfg(not(unix))]
    {
        Ok(status.code().unwrap_or(1))
    }
}

enum UpstreamError {
    Forbidden,
    ConnectFailed,
}

fn connect_upstream(policy: &RelayPolicy, host: &str, port: u16) -> Result<TcpStream, UpstreamError> {
    if let Some(addr) = policy.override_for(host, port) {
        return TcpStream::connect_timeout(&addr, UPSTREAM_CONNECT_TIMEOUT).map_err(|_| UpstreamError::ConnectFailed);
    }
    let addrs: Vec<SocketAddr> = (host, port).to_socket_addrs().map_err(|_| UpstreamError::ConnectFailed)?.collect();
    if addrs.is_empty() {
        return Err(UpstreamError::ConnectFailed);
    }
    let allowed: Vec<SocketAddr> = addrs.into_iter().filter(|a| policy.allow_loopback || !is_disallowed_ip(a.ip())).collect();
    if allowed.is_empty() {
        return Err(UpstreamError::Forbidden);
    }
    for addr in allowed {
        if let Ok(stream) = TcpStream::connect_timeout(&addr, UPSTREAM_CONNECT_TIMEOUT) {
            return Ok(stream);
        }
    }
    Err(UpstreamError::ConnectFailed)
}

fn is_http_method(method: &str) -> bool {
    matches!(method, "GET" | "HEAD" | "POST" | "PUT" | "DELETE" | "OPTIONS" | "PATCH")
}

/// Normalize a hostname to lowercase without trailing dot, rejecting empty or malformed names.
pub(crate) fn normalize_host(host: &str) -> Option<String> {
    let trimmed = host.strip_suffix('.').unwrap_or(host);
    if trimmed.is_empty() || trimmed.len() > 253 {
        return None;
    }
    if trimmed.bytes().any(|b| b.is_ascii_control() || b.is_ascii_whitespace() || matches!(b, b'/' | b'\\' | b'@' | b'?' | b'#')) {
        return None;
    }
    Some(trimmed.to_ascii_lowercase())
}

/// Parse `CONNECT host:port` (including bracketed IPv6 `[::1]:port`), validating port and syntax.
pub(crate) fn parse_connect_target(target: &str) -> Option<(String, u16)> {
    if target.is_empty() || target.bytes().any(|b| b.is_ascii_control() || b.is_ascii_whitespace() || matches!(b, b'/' | b'\\' | b'@' | b'?' | b'#')) {
        return None;
    }
    let (host, port_str) = if let Some(rest) = target.strip_prefix('[') {
        let (addr, port_part) = rest.split_once("]:")?;
        (addr, port_part)
    } else {
        let (h, p) = target.rsplit_once(':')?;
        if h.contains(':') {
            return None;
        }
        (h, p)
    };
    let port: u16 = port_str.parse().ok().filter(|p| *p != 0)?;
    let host = normalize_host(host)?;
    Some((host, port))
}

/// Parse `http://host[:port][/path]` into `(host, port, origin_form_path)`.
pub(crate) fn parse_http_proxy_target(target: &str) -> Option<(String, u16, String)> {
    let rest = target.strip_prefix("http://").or_else(|| target.get(..7).filter(|s| s.eq_ignore_ascii_case("http://")).and_then(|_| target.get(7..)))?;
    let (authority, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    if authority.is_empty() || authority.contains('@') || authority.contains('?') || authority.contains('#') {
        return None;
    }
    let (host, port) = if let Some(ipv6) = authority.strip_prefix('[') {
        if let Some((addr, port_str)) = ipv6.split_once("]:") {
            let port = port_str.parse::<u16>().ok().filter(|p| *p != 0)?;
            (addr, port)
        } else {
            let addr = ipv6.strip_suffix(']')?;
            (addr, 80)
        }
    } else if let Some((h, port_str)) = authority.rsplit_once(':') {
        if h.contains(':') {
            return None;
        }
        let port = port_str.parse::<u16>().ok().filter(|p| *p != 0)?;
        (h, port)
    } else {
        (authority, 80)
    };
    let host = normalize_host(host)?;
    Some((host, port, path.to_owned()))
}

/// True when `ip` is loopback, private, link-local, unspecified, multicast, CGNAT, or reserved
/// (prevents SSRF / DNS rebinding to local or internal services).
pub(crate) fn is_disallowed_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_disallowed_v4(v4),
        IpAddr::V6(v6) => is_disallowed_v6(v6),
    }
}

fn is_disallowed_v4(v4: Ipv4Addr) -> bool {
    let [a, b, c, _] = v4.octets();
    v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_unspecified()
        || v4.is_broadcast()
        || v4.is_multicast()
        || v4.is_documentation()
        || a == 0
        || (a == 100 && (b & 0b1100_0000) == 64)
        || (a == 192 && b == 0 && c == 0)
        || (a == 198 && (b == 18 || b == 19))
        || a >= 240
}

fn is_disallowed_v6(v6: Ipv6Addr) -> bool {
    if let Some(mapped) = v6.to_ipv4_mapped() {
        return is_disallowed_v4(mapped);
    }
    v6.is_loopback() || v6.is_unspecified() || v6.is_multicast() || v6.is_unique_local() || v6.is_unicast_link_local()
}

#[cfg(test)]
mod tests {
    use super::*;
    use craft_anything_evidence::ErrorCode;

    #[test]
    fn host_allowlist_and_target_parsing_reject_bypass_shapes() {
        let policy = RelayPolicy::allow_only(&["API.Anthropic.com."], &[443]);
        assert!(policy.allows_host_port("api.anthropic.com", 443));
        assert!(!policy.allows_host_port("api.anthropic.com", 80));
        assert!(!policy.allows_host_port("evil.com", 443));
        assert!(!policy.allows_host_port("api.anthropic.com.evil.com", 443));

        assert_eq!(parse_connect_target("api.anthropic.com:443"), Some(("api.anthropic.com".to_owned(), 443)));
        assert_eq!(parse_connect_target("user@api.anthropic.com:443"), None);
        assert_eq!(parse_connect_target("api.anthropic.com:0"), None);
        assert_eq!(parse_connect_target("api.anthropic.com:443/path"), None);
        assert_eq!(parse_http_proxy_target("http://api.anthropic.com/v1/messages"), Some(("api.anthropic.com".to_owned(), 80, "/v1/messages".to_owned())));
        assert_eq!(parse_http_proxy_target("http://evil@api.anthropic.com/"), None);
    }

    #[test]
    fn disallowed_ips_block_loopback_private_link_local_and_cgnat() {
        for blocked in
            ["127.0.0.1", "10.0.0.1", "172.16.0.1", "192.168.1.1", "169.254.169.254", "100.64.0.1", "0.0.0.0", "::1", "fe80::1", "fc00::1", "::ffff:127.0.0.1"]
        {
            let ip: IpAddr = blocked.parse().expect("valid test ip");
            assert!(is_disallowed_ip(ip), "{blocked} must be disallowed");
        }
        for public in ["1.1.1.1", "8.8.8.8", "2606:4700:4700::1111"] {
            let ip: IpAddr = public.parse().expect("valid test ip");
            assert!(!is_disallowed_ip(ip), "{public} must be allowed");
        }
    }

    #[cfg(unix)]
    #[test]
    fn absent_relay_directory_fails_closed() {
        let dir = tempfile::tempdir().expect("dir");
        let missing = dir.path().join("no-such-relay-dir");
        let err = NetworkRelay::start_in(&missing, RelayPolicy::default_for_deep()).expect_err("must fail closed");
        assert_eq!(err.code, ErrorCode::FeatureMissing);
        assert!(err.message.contains("Deep mode") && err.message.contains("relay"), "{}", err.message);
    }

    #[cfg(unix)]
    #[test]
    fn loopback_proxy_bridges_connect_and_http_to_relay_and_enforces_allowlist() {
        use std::io::{Read, Write};

        let allowed_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind allowed");
        let allowed_addr = allowed_listener.local_addr().expect("allowed addr");
        let allowed_port = allowed_addr.port();
        let blocked_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind blocked");
        let blocked_addr = blocked_listener.local_addr().expect("blocked addr");
        let blocked_port = blocked_addr.port();
        allowed_listener.set_nonblocking(true).expect("nb");
        blocked_listener.set_nonblocking(true).expect("nb");

        let stop = Arc::new(AtomicBool::new(false));
        let blocked_hits = Arc::new(AtomicUsize::new(0));
        let (s1, s2, bh) = (stop.clone(), stop.clone(), blocked_hits.clone());

        let t1 = std::thread::spawn(move || {
            while !s1.load(Ordering::SeqCst) {
                match allowed_listener.accept() {
                    Ok((mut s, _)) => {
                        let _ = s.set_nonblocking(false);
                        let mut buf = Vec::new();
                        let _ = s.read_to_end(&mut buf);
                        let _ = s.write_all(b"OK:");
                        let _ = s.write_all(&buf);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(5)),
                    Err(_) => break,
                }
            }
        });
        let t2 = std::thread::spawn(move || {
            while !s2.load(Ordering::SeqCst) {
                match blocked_listener.accept() {
                    Ok(_) => {
                        bh.fetch_add(1, Ordering::SeqCst);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(5)),
                    Err(_) => break,
                }
            }
        });

        let policy = RelayPolicy::allow_only(&["allowed.example.test"], &[allowed_port])
            .with_override("allowed.example.test", allowed_port, allowed_addr)
            .with_override("blocked.example.test", blocked_port, blocked_addr)
            .with_loopback(true);
        let relay = NetworkRelay::start(policy).expect("relay");
        let bridge = LoopbackProxy::start(relay.socket_path()).expect("loopback bridge");
        assert!(bridge.proxy_url().starts_with("http://127.0.0.1:"));

        // Positive control: CONNECT through loopback bridge reaches allowed host.
        let mut s = TcpStream::connect(bridge.addr()).expect("connect loopback");
        s.write_all(format!("CONNECT allowed.example.test:{allowed_port} HTTP/1.1\r\nHost: allowed.example.test:{allowed_port}\r\n\r\n").as_bytes())
            .expect("write connect");
        let mut head = Vec::new();
        let mut b = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") && head.len() < 4096 {
            assert_eq!(s.read(&mut b).expect("read head"), 1);
            head.push(b[0]);
        }
        assert!(String::from_utf8_lossy(&head).starts_with("HTTP/1.1 200"), "{}", String::from_utf8_lossy(&head));
        s.write_all(b"HELLO").expect("write body");
        s.shutdown(std::net::Shutdown::Write).expect("shutdown write");
        let mut reply = String::new();
        s.read_to_string(&mut reply).expect("read reply");
        assert_eq!(reply, "OK:HELLO");

        // Negative control: unlisted host is rejected 403 and never reaches blocked listener.
        let mut s_bad = TcpStream::connect(bridge.addr()).expect("connect loopback");
        s_bad
            .write_all(format!("CONNECT blocked.example.test:{blocked_port} HTTP/1.1\r\nHost: blocked.example.test:{blocked_port}\r\n\r\n").as_bytes())
            .expect("write blocked connect");
        let mut bad_reply = String::new();
        s_bad.read_to_string(&mut bad_reply).expect("read 403");
        assert!(bad_reply.starts_with("HTTP/1.1 403"), "{bad_reply}");
        assert_eq!(blocked_hits.load(Ordering::SeqCst), 0);

        stop.store(true, Ordering::SeqCst);
        let _ = t1.join();
        let _ = t2.join();
    }
}

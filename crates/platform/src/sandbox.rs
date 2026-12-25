//! Keeps a child process away from the operator's config folder.
//!
//! The tool-level guard only sees what goes through `Engine::call`. A builder in Deep mode also
//! runs programs of its own (a build command, an agent CLI, a check, a screenshot helper), and
//! those could write `config.toml` or `config.pending.toml` directly and make the app run a
//! command the next time it loads its settings. A [`ConfigShield`] closes that route: the child is
//! started through `bwrap` with the config folder mounted read-only, so the write fails with
//! `EROFS` whatever path or link the program uses to reach it.
//!
//! The shield is an allowlist. The child sees the whole disk read-write except what is listed
//! here, so each writable place and each outside resource is named, and anything that would let a
//! writable place lead back into the protected set is refused when the shield is built.
//!
//! # Protected (mounted read-only)
//!
//! - every config folder (each one keeps its own identity, also when it sits inside another);
//! - every other mount of the same files (a bind mount of the folder at a second path), read from
//!   the mount table. A mount below a config folder may be another disk: the other mounts of that
//!   disk that show the same files are protected too;
//! - the target of every link inside a config folder that leaves it (a dotfile manager links
//!   `config.toml` to its own store), at any depth;
//! - the folder of the running executable when the child could write there: the app reads
//!   `portable.txt` beside it to pick the config folder, so creating that file, or replacing the
//!   program, would move the config into the child's hands;
//! - every folder above those paths is bound onto itself first, so it becomes a mount point and
//!   cannot be renamed away to put a fake config folder in its place.
//!
//! # Writable zones
//!
//! Only two kinds of place are writable *inside* the protected set: `investigations/` of each
//! config folder (the MCP child saves its evidence there) and the paths the caller names with
//! [`ConfigShield::writable`] (the project the builder works on). Nothing the app reads as
//! settings may lead into those zones, and they may not hold or sit inside protected paths:
//!
//! - a link in a config folder whose target is in a writable zone is refused (the child could
//!   rewrite the target and so the file the app reads);
//! - a writable path that holds a protected path, or sits inside one outside `investigations/`, is
//!   refused. A project inside the config folder therefore cannot be shielded: keep projects (and
//!   the projects folder setting) outside it, and do not run the app from a folder inside the
//!   project;
//! - `investigations/` may not share files with a protected path by way of a mount: when it is a
//!   mount of the config folder (or of a folder above it), or a protected folder is mounted inside
//!   it, the shield is refused.
//!
//! # Names
//!
//! The mounts protect files, but the app resolves them by name (`config_dir()` and
//! `Settings::path()`). A name is stable only if no link on the way can be replaced by the child.
//! Every link component of every configured folder is therefore checked, and the shield refuses
//! when the folder that holds the link is one the child can write (the link could then be
//! repointed at a fake config folder). A `~/.config` that is a link into a dotfile store is such a
//! case: set `CRAFT_ANYTHING_CONFIG_DIR` to the real path.
//!
//! # The launcher
//!
//! `bwrap` builds the shield, so a replaced `bwrap` defeats it. Only a system copy is accepted
//! (`/usr/bin/bwrap` and the other paths in `LAUNCHER_PATHS`), never one found through the
//! builder's PATH, and only when the file and every folder above it belong to root and cannot be
//! written by group or others. The accepted file is run by its canonical path and an untrusted
//! one is never started, not even for the start-up probe.
//!
//! # Network and host services
//!
//! Deep-mode children run in an isolated network namespace (`--unshare-net`), so host loopback
//! TCP services, host abstract Unix sockets, and direct outbound TCP/UDP/ICMP are unreachable.
//! Outbound traffic is permitted only through an out-of-sandbox HTTP (`CONNECT` / absolute-URI)
//! relay ([`relay::NetworkRelay`]) enforcing an allowlist of hosts and ports ([`RelayPolicy`]) and
//! blocking loopback/private destination IPs. The relay is exposed inside the sandbox solely as a
//! read-only Unix socket bind at [`SANDBOX_SOCKET_PATH`] (named in [`PROXY_SOCKET_ENV`]); if the
//! relay fails to start or becomes inaccessible, the shield fails closed and refuses to start the
//! child.
//!
//! Programs outside the sandbox also act on the user's behalf through path-bound Unix sockets
//! (the session bus, the systemd manager, container engines, agents, other apps' control sockets).
//! To prevent access both to sockets present at launch and sockets created afterwards:
//!
//! - `/run` (and `/var/run` when it is a separate folder), `$XDG_RUNTIME_DIR` (when outside `/run`),
//!   and `/tmp/.X11-unix`, `/tmp/.ICE-unix`, `/tmp/.XIM-unix`, `/tmp/.font-unix` are replaced by
//!   fresh `--tmpfs` mounts inside the sandbox (with only [`SANDBOX_SOCKET_PATH`] mounted back
//!   inside `/run`);
//! - every other path-bound socket listed by the kernel (`/proc/net/unix`) at build time, plus its
//!   mount aliases, is masked with `--ro-bind /dev/null <socket>` (connections work through a
//!   read-only mount, so the socket itself is replaced by an empty file).
//!
//! Mounts are read as bytes, so a name that is not UTF-8 is still found, and a mount that exposes
//! only a folder inside the config folder is protected at its own mount point.
//!
//! # What this does not stop
//!
//! - `/tmp` itself stays shared with the host (aside from `.X11-unix`, `.ICE-unix`, `.XIM-unix` and
//!   `.font-unix`), because `crates/ai` currently stages per-run message files, OpenCode configs,
//!   DeepSeek Harness overlays and test scripts in `std::env::temp_dir()`. A path-bound socket
//!   created directly in `/tmp` (or in another shared writable folder) *after* the shield is built
//!   therefore remains reachable. On this host kernel (Landlock ABI 8), Landlock cannot filter
//!   path-bound Unix socket `connect()` either (`LANDLOCK_ACCESS_FS_RESOLVE_UNIX` requires ABI 9,
//!   and the workspace forbids `unsafe`).
//! - The child keeps write access to the rest of the user's files (shell start-up files, autostart
//!   entries, other programs' settings), which can run code later outside the sandbox. This closes
//!   the route to the app's own settings and restricts outbound network/host services, not every
//!   route to code execution as the user.
//!
//! There is no fallback: when the sandbox or its network relay cannot be set up,
//! [`ConfigShield::new`] fails and the program is never started unprotected. Only Linux has a
//! sandbox today; elsewhere the error says so.

pub mod relay;

use craft_anything_evidence::{ErrorCode, ToolError};
pub use relay::{NetworkRelay, PROXY_SOCKET_ENV, RelayPolicy, SANDBOX_SOCKET_PATH};
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

/// Most entries the scan of a config folder visits before it refuses (a config folder is small).
const SCAN_LIMIT: usize = 4096;
/// Deepest folder the scan enters.
const SCAN_DEPTH: usize = 8;

/// Links followed while checking the name of a config folder.
const NAME_HOPS: usize = 40;

/// What the shield learns from the running host before it mounts anything. Tests pass their own.
#[derive(Debug, Clone)]
struct Host {
    /// The mount table.
    mounts: Vec<Mount>,
    /// Every path a unix socket is bound to.
    sockets: Vec<PathBuf>,
    /// The folder of the running program: the app reads `portable.txt` there to pick its config.
    exe_dir: Option<PathBuf>,
    /// The user the child runs as.
    uid: u32,
    /// Host `$XDG_RUNTIME_DIR` (if set and resolved), hidden from the child with `--tmpfs`.
    xdg_runtime_dir: Option<PathBuf>,
}

impl Host {
    fn current() -> Result<Self, ToolError> {
        let exe_dir = std::env::current_exe().ok().and_then(|p| std::fs::canonicalize(p).ok()).and_then(|p| p.parent().map(Path::to_path_buf));
        let xdg_runtime_dir =
            std::env::var_os("XDG_RUNTIME_DIR").filter(|v| !v.is_empty()).map(PathBuf::from).and_then(|p| std::fs::canonicalize(&p).ok().or(Some(p)));
        Ok(Host { mounts: mount_table()?, sockets: socket_paths()?, exe_dir, uid: current_uid(), xdg_runtime_dir })
    }
}

/// A read-only view of the config folders and isolated network relay, applied to a child process.
#[derive(Debug, Clone)]
pub struct ConfigShield {
    bwrap: PathBuf,
    /// Canonical config folders.
    roots: Vec<PathBuf>,
    /// Everything mounted read-only: the roots, their other mounts, the targets of links that
    /// leave them (with their other mounts), and the folder of the running program.
    read_only: Vec<PathBuf>,
    /// Folders above `read_only`, bound onto themselves (outermost first) so they cannot be renamed.
    pins: Vec<PathBuf>,
    /// `investigations/` of every root: writable.
    evidence: Vec<PathBuf>,
    /// Canonical folders that stay writable, outside every protected path.
    writable: Vec<PathBuf>,
    /// Host runtime/socket directories replaced by fresh `--tmpfs` mounts inside the sandbox.
    hidden_runtime: Vec<PathBuf>,
    /// Sockets of host services, each replaced by an empty file for the child.
    masked: Vec<PathBuf>,
    /// Host-side allowlisted HTTP relay reached through a Unix socket mounted into the sandbox.
    relay: Option<Arc<NetworkRelay>>,
    /// In-sandbox helper (`<cli> sandbox-proxy --`) exposing `HTTPS_PROXY` on `127.0.0.1:<port>`.
    proxy_helper: Option<(PathBuf, Vec<OsString>)>,
}

impl ConfigShield {
    /// Shield `config_dirs` (every folder the app may read its settings from) using the system
    /// `bwrap` and the default Deep-mode relay allowlist. Fails when the sandbox or relay is
    /// unavailable, so the caller can refuse to run.
    pub fn new(config_dirs: &[PathBuf]) -> Result<Self, ToolError> {
        Self::new_with_policy(config_dirs, RelayPolicy::default_for_deep())
    }

    /// Like [`ConfigShield::new`] with an explicit [`RelayPolicy`].
    pub fn new_with_policy(config_dirs: &[PathBuf], policy: RelayPolicy) -> Result<Self, ToolError> {
        let bwrap = system_bwrap()?;
        let shield = Self::build_with_policy(config_dirs, bwrap, Host::current()?, policy)?;
        shield.trial()?;
        Ok(shield)
    }

    /// Like [`ConfigShield::new`] with a chosen `bwrap` (tests use an absent one to prove that the
    /// refusal holds).
    pub fn with_bwrap(config_dirs: &[PathBuf], bwrap: &Path) -> Result<Self, ToolError> {
        Self::with_bwrap_and_policy(config_dirs, bwrap, RelayPolicy::default_for_deep())
    }

    /// Like [`ConfigShield::with_bwrap`] with an explicit [`RelayPolicy`].
    pub fn with_bwrap_and_policy(config_dirs: &[PathBuf], bwrap: &Path, policy: RelayPolicy) -> Result<Self, ToolError> {
        // The program is checked before it is ever run, so an untrusted launcher never starts.
        let bwrap = trusted_launcher(bwrap).map_err(|why| unavailable(&why))?;
        probe(&bwrap)?;
        let shield = Self::build_with_policy(config_dirs, bwrap, Host::current()?, policy)?;
        shield.trial()?;
        Ok(shield)
    }

    #[cfg(test)]
    fn build_with(config_dirs: &[PathBuf], bwrap: PathBuf, host: Host) -> Result<Self, ToolError> {
        Self::build_with_policy(config_dirs, bwrap, host, RelayPolicy::default_for_deep())
    }

    fn build_with_policy(config_dirs: &[PathBuf], bwrap: PathBuf, host: Host, policy: RelayPolicy) -> Result<Self, ToolError> {
        let relay = start_relay_for_platform(policy)?;
        Self::build_with_relay(config_dirs, bwrap, host, relay)
    }

    fn build_with_relay(config_dirs: &[PathBuf], bwrap: PathBuf, host: Host, relay: Option<Arc<NetworkRelay>>) -> Result<Self, ToolError> {
        let home = std::env::var_os(crate::which::HOME_VAR).and_then(|h| std::fs::canonicalize(h).ok());
        let mut roots: Vec<PathBuf> = Vec::new();
        let mut evidence: Vec<PathBuf> = Vec::new();
        for dir in config_dirs {
            std::fs::create_dir_all(dir).map_err(|e| ToolError::io(format!("create {}", dir.display()), e))?;
            let real = std::fs::canonicalize(dir).map_err(|e| ToolError::io(format!("resolve {}", dir.display()), e))?;
            if real.parent().is_none() || home.as_ref().is_some_and(|h| h.starts_with(&real)) {
                return Err(bad(
                    format!("The config folder {} is the root or holds the home folder, so it cannot be mounted read-only.", real.display()),
                    "Point CRAFT_ANYTHING_CONFIG_DIR at a folder of its own.",
                ));
            }
            // A mount needs something to mount over: the evidence folder exists before the child
            // starts, or the child could create it (and anything else beside it) itself.
            let ev = real.join("investigations");
            std::fs::create_dir_all(&ev).map_err(|e| ToolError::io(format!("create {}", ev.display()), e))?;
            let is_real_dir = std::fs::symlink_metadata(&ev).is_ok_and(|m| m.is_dir());
            if !is_real_dir {
                return Err(bad(
                    format!("{} is a link, not a folder, so it cannot be the writable evidence folder.", ev.display()),
                    "Replace it with a plain folder.",
                ));
            }
            if !roots.contains(&real) {
                roots.push(real);
                evidence.push(ev);
            }
        }
        if let Some(r) = roots.iter().find(|r| evidence.iter().any(|e| r.starts_with(e))) {
            return Err(bad(
                format!("The config folder {} sits inside an evidence folder, which stays writable.", r.display()),
                "Point CRAFT_ANYTHING_CONFIG_DIR outside of investigations/.",
            ));
        }
        // The app finds its config by name; a name is only as stable as the links on the way.
        for dir in config_dirs {
            check_name(dir, &host, &roots, &evidence)?;
        }

        let mut walk = Walk { roots: &roots, evidence: &evidence, home: home.as_deref(), out: roots.clone(), budget: SCAN_LIMIT };
        for root in &roots {
            walk.scan(root, root, 0)?;
        }
        let mut read_only = walk.out;
        // `portable.txt` beside the program moves the config folder, and the program itself runs
        // with the user's rights next time: the folder stays read-only when the child could write it.
        if let Some(exe) = &host.exe_dir {
            let can_write = std::fs::metadata(exe).is_ok_and(|m| dir_writable(&m, host.uid));
            let covered = read_only.iter().any(|p| exe.starts_with(p)) && !evidence.iter().any(|e| exe.starts_with(e));
            if can_write && !covered {
                if exe.parent().is_none() || home.as_ref().is_some_and(|h| h.starts_with(exe)) {
                    return Err(bad(
                        format!("The program runs from {}, which is the root or holds the home folder, so it cannot be mounted read-only.", exe.display()),
                        "Run the app from a folder of its own.",
                    ));
                }
                read_only.insert(0, exe.clone());
            }
        }
        // Other mounts of the same files, for the roots and for the link targets alike.
        let known = read_only.clone();
        for path in &known {
            for alias in aliases_outside(&host.mounts, path, &evidence) {
                if alias.exists() && !read_only.contains(&alias) {
                    read_only.push(alias);
                }
            }
        }
        // The evidence folder stays writable, so it may not be, or reach, protected files by way
        // of a mount: that would hand the config folder back through it.
        for (root, ev) in roots.iter().zip(&evidence) {
            if let Some(p) = evidence_overlap(&host.mounts, ev, root, &read_only, &evidence) {
                return Err(bad(
                    format!("The evidence folder {} shares files with the protected path {}, so it cannot stay writable.", ev.display(), p.display()),
                    "Do not mount protected files over or inside investigations/, and keep it off a mount of the config folder.",
                ));
            }
        }
        // A link target or alias may not be, or sit in, a folder that stays writable.
        if let Some(p) = read_only.iter().filter(|p| !roots.contains(p)).find(|p| evidence.iter().any(|e| p.starts_with(e))) {
            return Err(bad(
                format!("{} is protected but sits inside an evidence folder, which stays writable.", p.display()),
                "Keep what the config folder links to outside investigations/.",
            ));
        }
        let pins = pins_for(&read_only);
        let hidden_runtime = hidden_runtime_dirs(&host, &read_only, &evidence, home.as_deref());
        let masked = masks(&host);
        let proxy_helper = default_proxy_helper();
        Ok(ConfigShield { bwrap, roots, read_only, pins, evidence, writable: Vec::new(), hidden_runtime, masked, relay, proxy_helper })
    }

    /// Keep `path` writable (the project the builder works on). Refused when it is, or holds, a
    /// protected path, or sits inside one outside `investigations/`: that would hand the config
    /// back, or let the child rewrite what the config links to.
    pub fn writable(mut self, path: &Path) -> Result<Self, ToolError> {
        let real = std::fs::canonicalize(path).map_err(|e| ToolError::io(format!("resolve {}", path.display()), e))?;
        if let Some(cfg) = self.read_only.iter().find(|p| p.starts_with(&real)) {
            return Err(bad(
                format!("The writable folder {} is, or holds, the protected path {}.", real.display(), cfg.display()),
                "Keep projects outside the config folder.",
            ));
        }
        if let Some(rt) = self.hidden_runtime.iter().find(|h| *h == &real || h.starts_with(&real) || real.starts_with(h)) {
            return Err(bad(
                format!("The writable folder {} is, or holds, the hidden runtime folder {}.", real.display(), rt.display()),
                "Keep projects outside system runtime and socket folders.",
            ));
        }
        let in_evidence = self.evidence.iter().any(|e| real.starts_with(e));
        if !in_evidence && let Some(cfg) = self.read_only.iter().find(|p| real.starts_with(p)) {
            return Err(bad(
                format!("The writable folder {} sits inside the protected path {}.", real.display(), cfg.display()),
                "Keep projects (and the projects folder setting) outside the config folder.",
            ));
        }
        if !self.writable.contains(&real) {
            self.writable.push(real);
        }
        Ok(self)
    }

    /// Verify the network relay is alive and its host socket accepts connections.
    pub fn check_relay(&self) -> Result<(), ToolError> {
        if !cfg!(target_os = "linux") {
            return Err(unavailable(&format!("{} has no sandbox for them yet.", std::env::consts::OS)));
        }
        let Some(relay) = &self.relay else {
            return Err(unavailable("the network relay for Deep mode is absent."));
        };
        relay.check_accessible().map_err(|why| unavailable(&why))
    }

    /// Path inside the sandbox where the relay's Unix socket is mounted.
    pub fn relay_socket_in_sandbox(&self) -> &'static Path {
        Path::new(SANDBOX_SOCKET_PATH)
    }

    #[cfg(test)]
    pub(crate) fn relay_socket_path(&self) -> Option<&Path> {
        self.relay.as_deref().map(NetworkRelay::socket_path)
    }

    #[cfg(test)]
    pub(crate) fn with_proxy_helper(mut self, program: PathBuf, lead: Vec<OsString>) -> Self {
        self.proxy_helper = Some((program, lead));
        self
    }

    /// The program and leading arguments that start `program` under the shield, wrapping through
    /// the in-sandbox `HTTPS_PROXY` loopback bridge when the CLI helper is available.
    pub(crate) fn wrap_command(&self, program: &OsString, lead: &[OsString]) -> (OsString, Vec<OsString>) {
        if let Some((helper, helper_lead)) = &self.proxy_helper {
            let mut combined = Vec::with_capacity(helper_lead.len() + 1 + lead.len());
            combined.extend(helper_lead.iter().cloned());
            combined.push(program.clone());
            combined.extend(lead.iter().cloned());
            self.wrap(&helper.clone().into_os_string(), &combined)
        } else {
            self.wrap(program, lead)
        }
    }

    /// The program and leading arguments that start `program` under the shield. The caller's own
    /// arguments follow.
    pub(crate) fn wrap(&self, program: &OsString, lead: &[OsString]) -> (OsString, Vec<OsString>) {
        let mut args: Vec<OsString> = vec!["--dev-bind".into(), "/".into(), "/".into()];
        if cfg!(target_os = "linux") {
            args.push("--unshare-net".into());
        }
        for dir in &self.hidden_runtime {
            args.extend(["--tmpfs".into(), dir.into()]);
        }
        if cfg!(target_os = "linux") {
            let sandbox_sock = Path::new(SANDBOX_SOCKET_PATH);
            if let Some(parent) = sandbox_sock.parent() {
                args.extend(["--dir".into(), parent.into()]);
            }
            // Fail closed if the relay stopped or disappeared after `ConfigShield::new`: binding a
            // missing sentinel causes `bwrap` itself to fail before execing the child.
            let host_sock = match &self.relay {
                Some(relay) if relay.is_alive() => relay.socket_path().to_path_buf(),
                _ => PathBuf::from("/nonexistent-craft-anything-relay-absent"),
            };
            args.extend(["--ro-bind".into(), host_sock.into(), sandbox_sock.into()]);
            args.extend(["--setenv".into(), PROXY_SOCKET_ENV.into(), sandbox_sock.into()]);
        }
        for p in &self.pins {
            if self.hidden_runtime.iter().any(|h| p == h || h.starts_with(p) || p.starts_with(h)) {
                continue;
            }
            args.extend(["--bind".into(), p.into(), p.into()]);
        }
        for p in &self.read_only {
            args.extend(["--ro-bind".into(), p.into(), p.into()]);
        }
        // Mounted after the read-only layer, so they win; the shield refused any that holds a
        // protected path.
        for w in self.evidence.iter().chain(&self.writable) {
            args.extend(["--bind".into(), w.into(), w.into()]);
        }
        // A connection to a socket works through a read-only mount, so the socket itself is
        // replaced by an empty file. Paths inside a `--tmpfs` runtime dir are already hidden.
        for path in &self.masked {
            if self.hidden_runtime.iter().any(|dir| path.starts_with(dir)) {
                continue;
            }
            args.extend(["--ro-bind".into(), "/dev/null".into(), path.into()]);
        }
        // The child stays in the caller's process group, so a timeout still kills it.
        args.push("--die-with-parent".into());
        args.push("--".into());
        args.push(program.clone());
        args.extend(lead.iter().cloned());
        (self.bwrap.clone().into_os_string(), args)
    }

    /// The config folders mounted read-only, for messages and tests.
    pub fn protected(&self) -> &[PathBuf] {
        &self.roots
    }

    /// Starts a trivial program with the real mounts, so a mount that cannot be set up (a folder
    /// that is busy, a path the kernel refuses) and an unreachable relay are found now and not when
    /// the builder runs.
    fn trial(&self) -> Result<(), ToolError> {
        self.check_relay()?;
        let (program, args) = self.wrap(&"true".into(), &[]);
        let ok = std::process::Command::new(program)
            .args(args)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if ok { Ok(()) } else { Err(unavailable("the mounts that protect the config folder could not be set up.")) }
    }
}

fn start_relay_for_platform(policy: RelayPolicy) -> Result<Option<Arc<NetworkRelay>>, ToolError> {
    if cfg!(target_os = "linux") { Ok(Some(Arc::new(NetworkRelay::start(policy)?))) } else { Ok(None) }
}

fn default_proxy_helper() -> Option<(PathBuf, Vec<OsString>)> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let cli = crate::which::self_cli_path()?;
    supports_sandbox_proxy(&cli).then(|| (cli, vec!["sandbox-proxy".into(), "--".into()]))
}

fn supports_sandbox_proxy(cli: &Path) -> bool {
    type CachedHelper = (PathBuf, Option<std::time::SystemTime>, bool);
    static CACHE: crate::sync::Mutex<Option<CachedHelper>> = crate::sync::Mutex::new(None);
    let mtime = std::fs::metadata(cli).and_then(|m| m.modified()).ok();
    if let Ok(guard) = CACHE.lock()
        && let Some((cached_path, cached_mtime, supported)) = guard.as_ref()
        && cached_path == cli
        && *cached_mtime == mtime
    {
        return *supported;
    }
    let supported = std::process::Command::new(cli)
        .args(["sandbox-proxy", "--help"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if let Ok(mut guard) = CACHE.lock() {
        *guard = Some((cli.to_path_buf(), mtime, supported));
    }
    supported
}

const TMP_SOCKET_SUBDIRS: [&str; 4] = ["/tmp/.X11-unix", "/tmp/.ICE-unix", "/tmp/.XIM-unix", "/tmp/.font-unix"];

/// Runtime and socket folders replaced with `--tmpfs` inside the sandbox so path-bound sockets
/// created after launch remain invisible/unreachable.
fn hidden_runtime_dirs(host: &Host, read_only: &[PathBuf], evidence: &[PathBuf], home: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    let is_real_dir = |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir());
    let mut push_if_safe = |cand: PathBuf| {
        if !is_real_dir(&cand) || cand.parent().is_none() {
            return;
        }
        if home.is_some_and(|h| h == cand || h.starts_with(&cand)) {
            return;
        }
        if read_only.iter().chain(evidence).any(|p| *p == cand || cand.starts_with(p)) {
            return;
        }
        if !dirs.contains(&cand) {
            dirs.push(cand);
        }
    };
    push_if_safe(PathBuf::from("/run"));
    push_if_safe(PathBuf::from("/var/run"));
    if let Some(xdg) = &host.xdg_runtime_dir
        && !xdg.starts_with("/run")
    {
        push_if_safe(xdg.clone());
    }
    for sub in TMP_SOCKET_SUBDIRS {
        push_if_safe(PathBuf::from(sub));
    }
    dirs
}

thread_local! {
    static AMBIENT: std::cell::RefCell<Option<ConfigShield>> = const { std::cell::RefCell::new(None) };
}

/// While alive, every [`Process`](crate::process::Process) that this thread starts without a
/// shield of its own runs under the one given here. Probes and helper programs of the builder
/// (a `--help` check, a model list, a clean-up) start through the same call as the main run, so a
/// scope covers them without every call site naming the shield. The scope belongs to one thread: a
/// thread started inside it enters its own scope.
#[derive(Debug)]
pub struct ShieldScope {
    previous: Option<ConfigShield>,
}

impl ShieldScope {
    /// Runs this thread's processes under `shield` (or none) until the guard drops.
    pub fn enter(shield: Option<ConfigShield>) -> Self {
        let previous = AMBIENT.with(|a| a.replace(shield));
        ShieldScope { previous }
    }
}

impl Drop for ShieldScope {
    fn drop(&mut self) {
        let previous = self.previous.take();
        AMBIENT.with(|a| a.replace(previous));
    }
}

/// The shield this thread currently runs under.
pub(crate) fn ambient() -> Option<ConfigShield> {
    AMBIENT.with(|a| a.borrow().clone())
}

fn bad(message: String, remediation: &str) -> ToolError {
    ToolError::new(ErrorCode::BadSettings, message).with_remediation(remediation)
}

/// What a walk over the config folders needs, and what it finds.
struct Walk<'a> {
    roots: &'a [PathBuf],
    evidence: &'a [PathBuf],
    home: Option<&'a Path>,
    /// The roots, then what links in them point at outside the roots.
    out: Vec<PathBuf>,
    budget: usize,
}

impl Walk<'_> {
    /// Walks a config folder (never into a link) and collects what links in it point at outside the
    /// roots. Refuses what cannot be protected: a hard-linked file, a link that dangles, goes through
    /// other links or leads into a writable zone, a link to a folder that holds the home folder.
    fn scan(&mut self, dir: &Path, root: &Path, depth: usize) -> Result<(), ToolError> {
        if depth > SCAN_DEPTH {
            return Err(bad(format!("{} is nested too deeply to check.", dir.display()), "Flatten the config folder."));
        }
        let entries = std::fs::read_dir(dir).map_err(|e| ToolError::io(format!("read {}", dir.display()), e))?;
        for entry in entries {
            let entry = entry.map_err(|e| ToolError::io(format!("read {}", dir.display()), e))?;
            self.budget =
                self.budget.checked_sub(1).ok_or_else(|| bad(format!("{} holds too many entries to check.", root.display()), "Clean up the config folder."))?;
            let path = entry.path();
            let kind = entry.file_type().map_err(|e| ToolError::io(format!("inspect {}", path.display()), e))?;
            if kind.is_symlink() {
                if let Some(target) = self.resolve_link(&path)?
                    && !self.out.contains(&target)
                {
                    self.out.push(target);
                }
            } else if kind.is_dir() {
                // The evidence folder is the writable exception; it is not config.
                if depth == 0 && path == root.join("investigations") {
                    continue;
                }
                self.scan(&path, root, depth + 1)?;
            } else if kind.is_file() {
                let meta = entry.metadata().map_err(|e| ToolError::io(format!("inspect {}", path.display()), e))?;
                refuse_hard_link(&path, &meta)?;
            }
        }
        Ok(())
    }

    /// Where a link inside a config folder really leads, when that is outside every root.
    fn resolve_link(&self, link: &Path) -> Result<Option<PathBuf>, ToolError> {
        let canonical = std::fs::canonicalize(link).map_err(|_| {
            bad(format!("The link {} does not lead to an existing file, so it cannot be protected.", link.display()), "Remove or repair the link.")
        })?;
        // A name the app reads as config must not lead where the child can write.
        if self.evidence.iter().any(|e| canonical.starts_with(e)) {
            return Err(bad(
                format!("The link {} leads to {}, inside a folder that stays writable.", link.display(), canonical.display()),
                "Keep what the config folder links to outside investigations/.",
            ));
        }
        if self.roots.iter().any(|r| canonical.starts_with(r)) {
            return Ok(None);
        }
        let direct = std::fs::read_link(link).map_err(|e| ToolError::io(format!("read link {}", link.display()), e))?;
        let direct = normalize(&if direct.is_absolute() { direct } else { link.parent().unwrap_or(Path::new("/")).join(direct) });
        if direct != canonical {
            return Err(bad(
                format!("The link {} reaches {} through other links, which the child could repoint.", link.display(), canonical.display()),
                "Point the link straight at the final file, by its real path.",
            ));
        }
        if canonical.parent().is_none() || self.home.is_some_and(|h| h.starts_with(&canonical)) {
            return Err(bad(
                format!("The link {} leads to {}, which holds the home folder, so it cannot be mounted read-only.", link.display(), canonical.display()),
                "Point the link at a file or folder of its own.",
            ));
        }
        let meta = std::fs::metadata(&canonical).map_err(|e| ToolError::io(format!("inspect {}", canonical.display()), e))?;
        refuse_hard_link(&canonical, &meta)?;
        Ok(Some(canonical))
    }
}

/// One step of a path, as `check_name` walks it.
enum Piece {
    Root,
    Parent,
    Name(OsString),
}

fn pieces(path: &Path) -> Vec<Piece> {
    path.components()
        .filter_map(|c| match c {
            Component::CurDir => None,
            Component::ParentDir => Some(Piece::Parent),
            Component::RootDir | Component::Prefix(_) => Some(Piece::Root),
            Component::Normal(n) => Some(Piece::Name(n.to_owned())),
        })
        .collect()
}

/// The app finds its config by name, and a name is only as stable as the links on the way. Follows
/// every component of `dir` and refuses a link that sits in a folder the child can write (it could
/// repoint the link, and the app would read another folder).
fn check_name(dir: &Path, host: &Host, roots: &[PathBuf], evidence: &[PathBuf]) -> Result<(), ToolError> {
    let absolute =
        if dir.is_absolute() { dir.to_owned() } else { std::env::current_dir().map_err(|e| ToolError::io("read the current folder".to_owned(), e))?.join(dir) };
    let mut pending = pieces(&absolute);
    pending.reverse();
    let mut at = PathBuf::from("/");
    let mut hops = 0;
    while let Some(piece) = pending.pop() {
        match piece {
            Piece::Root => at = PathBuf::from("/"),
            Piece::Parent => {
                at.pop();
            }
            Piece::Name(name) => {
                let next = at.join(&name);
                match std::fs::symlink_metadata(&next) {
                    Ok(meta) if meta.file_type().is_symlink() => {
                        hops += 1;
                        let target = std::fs::read_link(&next).map_err(|e| ToolError::io(format!("read link {}", next.display()), e))?;
                        let unstable = hops > NAME_HOPS || link_replaceable(&at, &meta, host, roots, evidence);
                        if unstable {
                            let real = std::fs::canonicalize(dir).map(|p| p.display().to_string()).unwrap_or_else(|_| "its real path".to_owned());
                            return Err(bad(
                                format!(
                                    "The config folder {} is reached through the link {}, which sits in {}, a folder the builder's programs can write; they could repoint it.",
                                    dir.display(),
                                    next.display(),
                                    at.display()
                                ),
                                &format!("Set CRAFT_ANYTHING_CONFIG_DIR to the real path ({real})."),
                            ));
                        }
                        let mut steps = pieces(&target);
                        steps.reverse();
                        pending.extend(steps);
                    }
                    _ => at = next,
                }
            }
        }
    }
    Ok(())
}

/// Whether the child could replace the link `meta` that sits in `parent`.
fn link_replaceable(parent: &Path, link: &std::fs::Metadata, host: &Host, roots: &[PathBuf], evidence: &[PathBuf]) -> bool {
    if evidence.iter().any(|e| parent.starts_with(e)) {
        return true;
    }
    if roots.iter().any(|r| parent.starts_with(r)) {
        return false;
    }
    std::fs::metadata(parent).map(|dir| can_replace(&dir, link, host.uid)).unwrap_or(true)
}

/// Whether the user `uid` can remove or rename the link `link` in the folder `dir`.
#[cfg(unix)]
fn can_replace(dir: &std::fs::Metadata, link: &std::fs::Metadata, uid: u32) -> bool {
    use std::os::unix::fs::MetadataExt;
    let mode = dir.mode();
    let sticky = mode & 0o1000 != 0;
    uid == 0 || dir.uid() == uid || mode & 0o020 != 0 || (mode & 0o002 != 0 && (!sticky || link.uid() == uid))
}

#[cfg(not(unix))]
fn can_replace(_dir: &std::fs::Metadata, _link: &std::fs::Metadata, _uid: u32) -> bool {
    true
}

/// Whether the user `uid` can create files in the folder `dir`.
#[cfg(unix)]
fn dir_writable(dir: &std::fs::Metadata, uid: u32) -> bool {
    use std::os::unix::fs::MetadataExt;
    uid == 0 || dir.uid() == uid || dir.mode() & 0o022 != 0
}

#[cfg(not(unix))]
fn dir_writable(_dir: &std::fs::Metadata, _uid: u32) -> bool {
    true
}

/// The user this process runs as (0, which counts as able to write anywhere, when unknown).
#[cfg(unix)]
fn current_uid() -> u32 {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata("/proc/self").map(|m| m.uid()).unwrap_or(0)
}

#[cfg(not(unix))]
fn current_uid() -> u32 {
    0
}

/// The same inode answers writes through any mount, so a file with a second name cannot be
/// protected by mounting one of them read-only.
fn refuse_hard_link(path: &Path, meta: &std::fs::Metadata) -> Result<(), ToolError> {
    if is_hard_linked(meta) {
        return Err(bad(
            format!("{} has more than one hard link, so a read-only mount cannot protect it.", path.display()),
            "Replace the file with a copy that has a single name.",
        ));
    }
    Ok(())
}

#[cfg(unix)]
fn is_hard_linked(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    meta.is_file() && meta.nlink() > 1
}

#[cfg(not(unix))]
fn is_hard_linked(_meta: &std::fs::Metadata) -> bool {
    false
}

/// Removes `.` and `..` without looking at the disk.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Folders above `paths` (not `/`, not inside one of them), outermost first.
fn pins_for(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut pins: Vec<PathBuf> = Vec::new();
    for p in paths {
        for a in p.ancestors().skip(1) {
            if a.parent().is_none() || paths.iter().any(|q| a.starts_with(q)) || pins.iter().any(|x| x == a) {
                continue;
            }
            pins.push(a.to_owned());
        }
    }
    pins.sort_by(|a, b| a.components().count().cmp(&b.components().count()).then_with(|| a.cmp(b)));
    pins
}

/// One line of the mount table.
#[derive(Debug, Clone, PartialEq)]
struct Mount {
    dev: String,
    /// The folder of the disk that is mounted.
    root: PathBuf,
    /// Where it is mounted.
    point: PathBuf,
}

/// A path made of exactly these bytes. Names on disk are bytes, not text: a lossy conversion would
/// turn a name that is not UTF-8 into another one, and the mount of the real name would be missed.
fn path_from_bytes(bytes: Vec<u8>) -> PathBuf {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        PathBuf::from(std::ffi::OsString::from_vec(bytes))
    }
    #[cfg(not(unix))]
    {
        PathBuf::from(String::from_utf8_lossy(&bytes).into_owned())
    }
}

/// Unescapes the octal sequences (`\040`) the kernel writes in mount paths, byte by byte.
fn unescape(field: &[u8]) -> PathBuf {
    let mut out: Vec<u8> = Vec::with_capacity(field.len());
    let mut i = 0;
    while i < field.len() {
        let octal = (field[i] == b'\\' && i + 4 <= field.len())
            .then(|| std::str::from_utf8(&field[i + 1..i + 4]).ok().and_then(|d| u8::from_str_radix(d, 8).ok()))
            .flatten();
        match octal {
            Some(b) => {
                out.push(b);
                i += 4;
            }
            None => {
                out.push(field[i]);
                i += 1;
            }
        }
    }
    path_from_bytes(out)
}

fn parse_mounts(table: &[u8]) -> Vec<Mount> {
    table
        .split(|b| *b == b'\n')
        .filter_map(|line| {
            let f: Vec<&[u8]> = line.split(|b| b.is_ascii_whitespace()).filter(|w| !w.is_empty()).collect();
            // The device is `major:minor`, plain ASCII; the two paths keep their bytes.
            (f.len() > 5).then(|| Mount { dev: String::from_utf8_lossy(f[2]).into_owned(), root: unescape(f[3]), point: unescape(f[4]) })
        })
        .collect()
}

/// Where `path` lives on its disk: the device and the folder of that disk. The mount that serves
/// `path` is the most specific one, the latest when two share a point.
fn on_disk<'a>(mounts: &'a [Mount], path: &Path) -> Option<(&'a str, PathBuf)> {
    let host = mounts.iter().filter(|m| path.starts_with(&m.point)).max_by_key(|m| m.point.components().count())?;
    let rel = path.strip_prefix(&host.point).ok()?;
    Some((host.dev.as_str(), host.root.join(rel)))
}

/// Other paths at which the same files of `path` are visible: a bind mount or a second mount of
/// the same disk that holds `path`, and a mount that exposes only a folder *inside* `path` (the
/// mount point of such a descendant reaches part of the tree without passing through `path`, so
/// the read-only mount of `path` does not cover it).
///
/// A mount below `path` is carried along by the read-only mount of `path`, but its files can be
/// on another disk, and that disk can be mounted elsewhere too: those other mounts are aliases of
/// `path` as well.
fn aliases(mounts: &[Mount], path: &Path) -> Vec<PathBuf> {
    aliases_outside(mounts, path, &[])
}

/// Like [`aliases`], excluding `writable` subtrees (such as `investigations/`): mounts inside a
/// writable subtree are not protected sources of `path`, and aliases inside a writable subtree are
/// not covered by the read-only mount of `path` because [`ConfigShield::wrap`] remounts them
/// read-write.
fn aliases_outside(mounts: &[Mount], path: &Path, writable: &[PathBuf]) -> Vec<PathBuf> {
    let Some((dev, disk)) = on_disk(mounts, path) else { return Vec::new() };
    let in_writable = |p: &Path| writable.iter().any(|w| p.starts_with(w));
    let mut sources: Vec<(&str, PathBuf)> = vec![(dev, disk)];
    for m in mounts.iter().filter(|m| m.point != path && m.point.starts_with(path) && !in_writable(&m.point)) {
        sources.push((m.dev.as_str(), m.root.clone()));
    }
    let mut found: Vec<PathBuf> = Vec::new();
    for (dev, disk) in &sources {
        for m in mounts.iter().filter(|m| m.dev == *dev) {
            let alias = if let Ok(inside) = disk.strip_prefix(&m.root) {
                if inside.as_os_str().is_empty() { m.point.clone() } else { m.point.join(inside) }
            } else if m.root.starts_with(disk) {
                // A descendant of the files, seen at the point of this mount.
                m.point.clone()
            } else {
                continue;
            };
            let covered = alias == path || (alias.starts_with(path) && !in_writable(&alias));
            if !covered && !found.contains(&alias) {
                found.push(alias);
            }
        }
    }
    found
}

/// A protected path whose files (including submounts outside `evidence`) overlap the files seen at
/// the evidence folder `ev`, or at a mount below it. Those stay writable, and a mount that reaches
/// protected files from inside them would hand the config back. An evidence folder that is an
/// ordinary child of its config folder shares its disk location with that folder by design, and is
/// left out of the test.
fn evidence_overlap<'a>(mounts: &[Mount], ev: &Path, root: &Path, protected: &'a [PathBuf], evidence: &[PathBuf]) -> Option<&'a PathBuf> {
    let mut views: Vec<(&str, PathBuf)> = Vec::new();
    let serving = |p: &Path| mounts.iter().filter(|m| p.starts_with(&m.point)).max_by_key(|m| m.point.components().count()).map(|m| m.point.clone());
    if serving(ev) != serving(root)
        && let Some(view) = on_disk(mounts, ev)
    {
        views.push(view);
    }
    for m in mounts.iter().filter(|m| m.point != ev && m.point.starts_with(ev)) {
        views.push((m.dev.as_str(), m.root.clone()));
    }
    let in_evidence = |p: &Path| evidence.iter().any(|e| p.starts_with(e));
    protected.iter().find(|p| {
        let mut protected_views: Vec<(&str, PathBuf)> = on_disk(mounts, p).into_iter().collect();
        for m in mounts.iter().filter(|m| m.point.as_path() != p.as_path() && m.point.starts_with(p) && !in_evidence(&m.point)) {
            protected_views.push((m.dev.as_str(), m.root.clone()));
        }
        protected_views.iter().any(|(pdev, pdisk)| views.iter().any(|(dev, disk)| *dev == *pdev && (disk.starts_with(pdisk) || pdisk.starts_with(disk))))
    })
}

fn mount_table() -> Result<Vec<Mount>, ToolError> {
    if !cfg!(target_os = "linux") {
        return Ok(Vec::new());
    }
    let table = std::fs::read("/proc/self/mountinfo")
        .map_err(|_| unavailable("the list of mounts cannot be read, so other mounts of the config folder cannot be found."))?;
    Ok(parse_mounts(&table))
}

/// Every path a unix socket is bound to, from the kernel's table. Abstract sockets have no path
/// and cannot be hidden from a child that shares the network (see the module doc).
fn socket_paths() -> Result<Vec<PathBuf>, ToolError> {
    if !cfg!(target_os = "linux") {
        return Ok(Vec::new());
    }
    let table =
        std::fs::read("/proc/net/unix").map_err(|_| unavailable("the list of sockets cannot be read, so the services of this machine cannot be hidden."))?;
    Ok(parse_sockets(&table))
}

fn parse_sockets(table: &[u8]) -> Vec<PathBuf> {
    table
        .split(|b| *b == b'\n')
        .skip(1)
        .filter_map(|line| {
            // Num RefCount Protocol Flags Type St Inode Path: the inode is padded, so count words.
            let mut rest = line;
            for _ in 0..7 {
                rest = trim_start(rest);
                rest = &rest[rest.iter().position(|b| b.is_ascii_whitespace())? + 1..];
            }
            let path = trim_start(rest);
            path.starts_with(b"/").then(|| path_from_bytes(path.to_vec()))
        })
        .collect()
}

fn trim_start(bytes: &[u8]) -> &[u8] {
    let skip = bytes.iter().take_while(|b| b.is_ascii_whitespace()).count();
    &bytes[skip..]
}

#[cfg(unix)]
fn is_socket(path: &Path) -> bool {
    use std::os::unix::fs::FileTypeExt;
    std::fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_socket())
}

#[cfg(not(unix))]
fn is_socket(_path: &Path) -> bool {
    false
}

/// The sockets of the host's services (a container engine, the session bus, an agent), each as
/// it is reachable now, with its other mounts. A connection works through a read-only mount, so
/// the shield replaces each one with an empty file.
fn masks(host: &Host) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for socket in &host.sockets {
        let Ok(real) = std::fs::canonicalize(socket) else { continue };
        if !is_socket(&real) {
            continue;
        }
        for path in std::iter::once(real.clone()).chain(aliases(&host.mounts, &real)) {
            if is_socket(&path) && !out.contains(&path) {
                out.push(path);
            }
        }
    }
    out
}

fn unavailable(why: &str) -> ToolError {
    ToolError::unavailable(format!("Deep mode cannot start programs for the builder: {why}"))
        .with_remediation("Install bubblewrap (bwrap) and make sure unprivileged user namespaces are allowed, or turn Deep mode off.")
}

/// Where a system `bwrap` may live. The builder's own PATH is not searched: it can hold folders the
/// builder writes to, and the program found there would run outside the shield it is meant to build.
const LAUNCHER_PATHS: [&str; 4] = ["/usr/bin/bwrap", "/bin/bwrap", "/usr/local/bin/bwrap", "/run/current-system/sw/bin/bwrap"];

pub(crate) fn system_bwrap_path() -> Option<PathBuf> {
    system_bwrap().ok()
}

fn system_bwrap() -> Result<PathBuf, ToolError> {
    static FOUND: std::sync::OnceLock<Result<PathBuf, String>> = std::sync::OnceLock::new();
    FOUND
        .get_or_init(|| {
            if !cfg!(target_os = "linux") {
                return Err(format!("{} has no sandbox for them yet.", std::env::consts::OS));
            }
            let candidates: Vec<&Path> = LAUNCHER_PATHS.iter().map(Path::new).collect();
            let path = trusted_launcher_among(&candidates)?;
            probe(&path).map(|()| path).map_err(|e| e.message)
        })
        .clone()
        .map_err(|why| unavailable(&why))
}

/// The first of `candidates` that exists and is a trusted launcher, or why the last one was refused.
fn trusted_launcher_among(candidates: &[&Path]) -> Result<PathBuf, String> {
    let mut why = "the sandbox program bwrap is not installed in a system folder.".to_owned();
    for candidate in candidates {
        if !candidate.exists() {
            continue;
        }
        match trusted_launcher(candidate) {
            Ok(path) => return Ok(path),
            Err(reason) => why = reason,
        }
    }
    Err(why)
}

/// Accepts `path` only when the program that would run is owned by root and neither it nor any
/// folder above it can be changed by someone else. Returns the canonical path, so the file that was
/// checked is the one that runs (a link cannot be repointed afterwards).
#[cfg(unix)]
fn trusted_launcher(path: &Path) -> Result<PathBuf, String> {
    trusted_launcher_owned_by(path, &[0])
}

#[cfg(unix)]
fn trusted_launcher_owned_by(path: &Path, owners: &[u32]) -> Result<PathBuf, String> {
    let real = std::fs::canonicalize(path).map_err(|_| format!("the sandbox program bwrap at {} cannot be resolved.", path.display()))?;
    let file = std::fs::metadata(&real).map_err(|_| format!("the sandbox program bwrap at {} cannot be read.", real.display()))?;
    if !file.is_file() {
        return Err(format!("{} is not a regular file, so it is not accepted as the sandbox program bwrap.", real.display()));
    }
    for entry in real.ancestors() {
        let meta = std::fs::metadata(entry)
            .map_err(|_| format!("{} cannot be read, so the sandbox program bwrap at {} is not trusted.", entry.display(), real.display()))?;
        if untrusted_entry(&meta, owners) {
            return Err(format!(
                "the sandbox program bwrap at {} is not trusted: {} is not owned by root or can be changed by others.",
                real.display(),
                entry.display()
            ));
        }
    }
    Ok(real)
}

#[cfg(not(unix))]
fn trusted_launcher(path: &Path) -> Result<PathBuf, String> {
    Err(format!("{} cannot be checked as the sandbox program bwrap on this system.", path.display()))
}

/// True when `meta` belongs to none of `owners`, or when group or others can write to it.
/// A sticky folder (such as a store whose entries only their owners may replace) is allowed to be
/// group-writable: what matters is the entry below it, and that one is checked in turn.
#[cfg(unix)]
fn untrusted_entry(meta: &std::fs::Metadata, owners: &[u32]) -> bool {
    use std::os::unix::fs::MetadataExt;
    let shared_write = meta.mode() & 0o022 != 0;
    let sticky_dir = meta.is_dir() && meta.mode() & 0o1000 != 0;
    !owners.contains(&meta.uid()) || (shared_write && !sticky_dir)
}

/// Runs a trivial program under `bwrap`.
fn probe(bwrap: &Path) -> Result<(), ToolError> {
    if !cfg!(target_os = "linux") {
        return Err(unavailable(&format!("{} has no sandbox for them yet.", std::env::consts::OS)));
    }
    let ok = std::process::Command::new(bwrap)
        .args(["--dev-bind", "/", "/", "--die-with-parent", "--", "true"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if ok { Ok(()) } else { Err(unavailable(&format!("{} does not start (it needs unprivileged user namespaces).", bwrap.display()))) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owned(dirs: &[&Path]) -> Vec<PathBuf> {
        dirs.iter().map(|d| d.to_path_buf()).collect()
    }

    /// What a host that has no extra mounts and no service sockets looks like.
    fn host_with(mounts: Vec<Mount>, sockets: Vec<PathBuf>) -> Host {
        Host { mounts, sockets, exe_dir: None, uid: current_uid(), xdg_runtime_dir: None }
    }

    fn shield_on(dirs: &[&Path], host: Host) -> Result<ConfigShield, ToolError> {
        // The argument list does not need a working bwrap, only the folders.
        ConfigShield::build_with(&owned(dirs), PathBuf::from("bwrap"), host)
    }

    fn shield(dirs: &[&Path]) -> ConfigShield {
        shield_on(dirs, host_with(Vec::new(), Vec::new())).expect("shield")
    }

    fn refused(dirs: &[&Path]) -> ToolError {
        shield_on(dirs, host_with(Vec::new(), Vec::new())).expect_err("refused")
    }

    #[cfg(unix)]
    /// The system `bwrap`, or `None` (a skipped test) where it cannot run, unless the run demands it.
    fn usable_bwrap() -> Option<PathBuf> {
        match system_bwrap() {
            Ok(path) => Some(path),
            Err(e) => {
                assert!(std::env::var_os("CRAFT_ANYTHING_REQUIRE_SANDBOX").is_none(), "the sandbox is required for this run but unavailable: {}", e.message);
                eprintln!("skipped: no usable bwrap ({})", e.message);
                None
            }
        }
    }

    #[cfg(unix)]
    /// A shield that really mounts: built with the system `bwrap` and tried once.
    fn real_shield(bwrap: &Path, dirs: &[&Path], host: Host) -> ConfigShield {
        let shield = ConfigShield::build_with(&owned(dirs), bwrap.to_owned(), host).expect("shield");
        shield.trial().expect("the mounts can be set up");
        shield
    }

    /// Run this test binary's `inner_probe` under `shield` and return what the child saw.
    #[cfg(unix)]
    fn probe(shield: &ConfigShield, job: &str) -> String {
        let exe = std::env::current_exe().expect("exe").into_os_string();
        let lead: Vec<OsString> = ["--exact", "sandbox::tests::inner_probe", "--nocapture", "--test-threads=1"].map(OsString::from).to_vec();
        let (program, args) = shield.wrap(&exe, &lead);
        let out = std::process::Command::new(program)
            .args(args)
            .env("CA_SANDBOX_INNER", job)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("run under the shield");
        marker(&out, "the probe")
    }

    /// Run `inner_probe` inside a plain `bwrap --dev-bind / /` without network/runtime isolation
    /// (positive control proving the host service is reachable without `ConfigShield`'s isolation).
    #[cfg(unix)]
    fn probe_unisolated(bwrap: &Path, job: &str) -> String {
        let exe = std::env::current_exe().expect("exe");
        let out = std::process::Command::new(bwrap)
            .args(["--dev-bind", "/", "/", "--die-with-parent", "--"])
            .arg(exe)
            .args(["--exact", "sandbox::tests::inner_probe", "--nocapture", "--test-threads=1"])
            .env("CA_SANDBOX_INNER", job)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("run unisolated bwrap");
        marker(&out, "the unisolated probe")
    }

    #[cfg(unix)]
    /// The text after `INNER_RESULT=` in a child's output. A child that never reported fails the
    /// test, so a skipped inner test cannot pass for a result.
    fn marker(out: &std::process::Output, who: &str) -> String {
        let stdout = String::from_utf8_lossy(&out.stdout);
        match stdout.split_once("INNER_RESULT=") {
            Some((_, rest)) => rest.lines().next().unwrap_or("").trim().to_owned(),
            None => panic!("{who} reported nothing.\nstdout: {stdout}\nstderr: {}", String::from_utf8_lossy(&out.stderr)),
        }
    }

    /// The child half of [`probe`]: does nothing unless `CA_SANDBOX_INNER` names a job.
    #[cfg(unix)]
    #[test]
    fn inner_probe() {
        let Ok(job) = std::env::var("CA_SANDBOX_INNER") else { return };
        let result = match job.split_once(':') {
            Some(("connect", path)) => match std::os::unix::net::UnixStream::connect(path) {
                Ok(_) => "connected".to_owned(),
                Err(e) => format!("refused:{:?}", e.kind()),
            },
            Some(("write", path)) => match std::fs::write(path, "changed") {
                Ok(()) => "written".to_owned(),
                Err(e) => format!("refused:{:?}", e.kind()),
            },
            #[cfg(target_os = "linux")]
            Some(("connect-abstract", name)) => {
                use std::os::linux::net::SocketAddrExt;
                let addr = std::os::unix::net::SocketAddr::from_abstract_name(name).expect("abstract addr");
                match std::os::unix::net::UnixStream::connect_addr(&addr) {
                    Ok(_) => "connected".to_owned(),
                    Err(e) => format!("refused:{:?}", e.kind()),
                }
            }
            Some(("connect-tcp", addr_str)) => {
                use std::io::Read;
                let addr: std::net::SocketAddr = addr_str.parse().expect("socket addr");
                match std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_secs(2)) {
                    Ok(mut s) => {
                        let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                        let mut buf = String::new();
                        let _ = s.read_to_string(&mut buf);
                        format!("connected:{buf}")
                    }
                    Err(e) => format!("refused:{:?}", e.kind()),
                }
            }
            Some(("relay-connect", rest)) => inner_relay_connect(rest),
            Some(("loopback-connect", rest)) => inner_loopback_connect(rest),
            Some(("loopback-http", rest)) => inner_loopback_http(rest),
            Some(("wait-connect", rest)) => inner_wait_connect(rest),
            Some(("wait-relay-connect", rest)) => inner_wait_relay_connect(rest),
            _ => "unknown-job".to_owned(),
        };
        println!("INNER_RESULT={result}");
    }

    #[cfg(unix)]
    fn exchange_connect<S: std::io::Read + std::io::Write>(stream: &mut S, target: &str, payload: &str, shutdown_write: impl FnOnce(&mut S)) -> String {
        let req = format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n\r\n");
        if stream.write_all(req.as_bytes()).is_err() {
            return "relay-write-err".to_owned();
        }
        let mut head = Vec::new();
        let mut byte = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") && head.len() < 4096 {
            match stream.read(&mut byte) {
                Ok(0) => break,
                Ok(n) => head.extend_from_slice(&byte[..n]),
                Err(e) => return format!("relay-read-err:{:?}", e.kind()),
            }
        }
        let head_str = String::from_utf8_lossy(&head);
        let status = head_str.lines().next().unwrap_or_default().to_owned();
        if !status.contains("200") {
            return format!("status:{status}");
        }
        if stream.write_all(payload.as_bytes()).is_err() {
            return "tunnel-write-err".to_owned();
        }
        shutdown_write(stream);
        let mut reply = String::new();
        let _ = stream.read_to_string(&mut reply);
        format!("ok:{reply}")
    }

    #[cfg(unix)]
    fn inner_relay_connect(rest: &str) -> String {
        let Some((target, payload)) = rest.split_once('|') else { return "bad-job".to_owned() };
        let Ok(sock_path) = std::env::var(PROXY_SOCKET_ENV) else { return "missing-proxy-env".to_owned() };
        let mut stream = match std::os::unix::net::UnixStream::connect(&sock_path) {
            Ok(s) => s,
            Err(e) => return format!("relay-connect-err:{:?}", e.kind()),
        };
        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(3)));
        let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(3)));
        exchange_connect(&mut stream, target, payload, |s| {
            let _ = s.shutdown(std::net::Shutdown::Write);
        })
    }

    #[cfg(unix)]
    fn inner_loopback_connect(rest: &str) -> String {
        let Some((target, payload)) = rest.split_once('|') else { return "bad-job".to_owned() };
        let Ok(sock_path) = std::env::var(PROXY_SOCKET_ENV) else { return "missing-proxy-env".to_owned() };
        let bridge = match relay::LoopbackProxy::start(Path::new(&sock_path)) {
            Ok(b) => b,
            Err(e) => return format!("bridge-start-err:{}", e.message),
        };
        let mut stream = match std::net::TcpStream::connect_timeout(&bridge.addr(), std::time::Duration::from_secs(2)) {
            Ok(s) => s,
            Err(e) => return format!("loopback-connect-err:{:?}", e.kind()),
        };
        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(3)));
        let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(3)));
        exchange_connect(&mut stream, target, payload, |s| {
            let _ = s.shutdown(std::net::Shutdown::Write);
        })
    }

    #[cfg(unix)]
    fn inner_loopback_http(rest: &str) -> String {
        use std::io::{Read, Write};
        let Some((target, path)) = rest.split_once('|') else { return "bad-job".to_owned() };
        let Ok(sock_path) = std::env::var(PROXY_SOCKET_ENV) else { return "missing-proxy-env".to_owned() };
        let bridge = match relay::LoopbackProxy::start(Path::new(&sock_path)) {
            Ok(b) => b,
            Err(e) => return format!("bridge-start-err:{}", e.message),
        };
        let mut stream = match std::net::TcpStream::connect_timeout(&bridge.addr(), std::time::Duration::from_secs(2)) {
            Ok(s) => s,
            Err(e) => return format!("loopback-connect-err:{:?}", e.kind()),
        };
        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(3)));
        let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(3)));
        let req = format!("GET http://{target}{path} HTTP/1.1\r\nHost: {target}\r\nConnection: close\r\n\r\n");
        if stream.write_all(req.as_bytes()).is_err() {
            return "http-write-err".to_owned();
        }
        let mut reply = String::new();
        let _ = stream.read_to_string(&mut reply);
        reply.replace("\r\n", "|")
    }

    #[cfg(unix)]
    fn inner_wait_connect(rest: &str) -> String {
        let mut parts = rest.splitn(3, '|');
        let (Some(ready_file), Some(go_file), Some(sock_path)) = (parts.next(), parts.next(), parts.next()) else {
            return "bad-job".to_owned();
        };
        if std::fs::write(ready_file, "ready").is_err() {
            return "ready-write-failed".to_owned();
        }
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !Path::new(go_file).exists() {
            if std::time::Instant::now() >= deadline {
                return "timed-out-waiting".to_owned();
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        match std::os::unix::net::UnixStream::connect(sock_path) {
            Ok(_) => "connected".to_owned(),
            Err(e) => format!("refused:{:?}", e.kind()),
        }
    }

    #[cfg(unix)]
    fn inner_wait_relay_connect(rest: &str) -> String {
        let mut parts = rest.splitn(4, '|');
        let (Some(ready_file), Some(go_file), Some(target), Some(payload)) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
            return "bad-job".to_owned();
        };
        if std::fs::write(ready_file, "ready").is_err() {
            return "ready-write-failed".to_owned();
        }
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !Path::new(go_file).exists() {
            if std::time::Instant::now() >= deadline {
                return "timed-out-waiting".to_owned();
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        inner_relay_connect(&format!("{target}|{payload}"))
    }

    /// A temp folder with a canonical name (a link such as macOS `/var` would hide aliases).
    fn base() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().expect("dir");
        let real = std::fs::canonicalize(dir.path()).expect("real");
        (dir, real)
    }

    fn args_of(s: &ConfigShield) -> Vec<String> {
        s.wrap(&"sh".into(), &["-c".into()]).1.iter().map(|a| a.to_string_lossy().into_owned()).collect()
    }

    fn position(args: &[String], flag: &str, path: &Path) -> Option<usize> {
        let p = path.to_string_lossy();
        args.windows(3).position(|w| w[0] == flag && w[1] == p && w[2] == p)
    }

    #[test]
    fn missing_sandbox_is_refused() {
        let dir = tempfile::tempdir().expect("dir");
        let err = ConfigShield::with_bwrap(&[dir.path().to_owned()], &dir.path().join("no-such-bwrap")).expect_err("refused");
        assert_eq!(err.code, ErrorCode::FeatureMissing);
        assert!(err.message.contains("Deep mode"), "{}", err.message);
        // The refusal creates nothing: there is no half-built shield to run with.
        assert!(!dir.path().join("investigations").exists());
    }

    #[test]
    fn mounts_come_in_the_order_that_makes_them_hold() {
        let (_keep, base) = base();
        let cfg = base.join("a").join("cfg");
        let s = shield(&[&cfg]);
        let args = args_of(&s);
        let pin = position(&args, "--bind", &base.join("a")).expect("the folder above the config is pinned");
        let ro = position(&args, "--ro-bind", &cfg).expect("config mounted read-only");
        let rw = position(&args, "--bind", &cfg.join("investigations")).expect("evidence stays writable");
        assert!(pin < ro && ro < rw, "pin, then read-only, then writable: {args:?}");
        assert!(args.ends_with(&["--".into(), "sh".into(), "-c".into()]), "{args:?}");
        // A pin never covers the config folder itself, or the config could be renamed in a gap.
        assert!(position(&args, "--bind", &cfg).is_none());
    }

    #[test]
    fn pins_go_from_the_outermost_folder_inwards() {
        let pins = pins_for(&[PathBuf::from("/a/b/c/cfg"), PathBuf::from("/a/x/store.toml")]);
        let at = |p: &str| pins.iter().position(|x| x == Path::new(p)).unwrap_or(usize::MAX);
        assert!(at("/a") < at("/a/b") && at("/a/b") < at("/a/b/c"), "{pins:?}");
        assert!(!pins.iter().any(|p| p == Path::new("/")), "{pins:?}");
        assert_eq!(pins.iter().filter(|p| *p == Path::new("/a")).count(), 1);
    }

    #[test]
    fn writable_folder_cannot_hold_the_config() {
        let (_keep, base) = base();
        let config = base.join("cfg");
        let inside = config.join("project");
        let evidence = config.join("investigations").join("case");
        let outside = base.join("project");
        for dir in [&inside, &evidence, &outside] {
            std::fs::create_dir_all(dir).expect("project");
        }
        let s = shield(&[&config]);
        // A project inside the config folder would let the child rewrite what that folder links
        // to or what a later run reads, so it is refused.
        assert_eq!(s.clone().writable(&inside).expect_err("refused").code, ErrorCode::BadSettings);
        // The folder that holds the config is refused too.
        assert_eq!(s.clone().writable(&base).expect_err("refused").code, ErrorCode::BadSettings);
        // Controls: a project elsewhere, and one in the evidence folder, are fine.
        assert!(s.clone().writable(&outside).is_ok());
        assert!(s.writable(&evidence).is_ok());
    }

    #[test]
    fn home_folder_is_never_mounted_read_only() {
        let Some(home) = std::env::var_os(crate::which::HOME_VAR).map(PathBuf::from).filter(|h| h.is_dir()) else { return };
        let err = refused(&[&home]);
        assert_eq!(err.code, ErrorCode::BadSettings);
    }

    #[test]
    fn nested_config_folders_keep_each_one_protected_and_writable_evidence() {
        let (_keep, base) = base();
        let inner = base.join("inner");
        std::fs::create_dir_all(&inner).expect("inner");
        let s = shield(&[&base, &inner]);
        let args = args_of(&s);
        for root in [&base, &inner] {
            assert!(position(&args, "--ro-bind", root).is_some(), "{root:?} lost its read-only mount: {args:?}");
            let ev = root.join("investigations");
            let rw = position(&args, "--bind", &ev).unwrap_or_else(|| panic!("{ev:?} is not writable: {args:?}"));
            assert!(position(&args, "--ro-bind", root).is_some_and(|ro| ro < rw));
        }
    }

    #[test]
    fn a_config_folder_inside_the_evidence_folder_is_refused() {
        let (_keep, base) = base();
        let outer = base.join("outer");
        let hidden = outer.join("investigations").join("cfg");
        std::fs::create_dir_all(&hidden).expect("hidden");
        assert_eq!(refused(&[&outer, &hidden]).code, ErrorCode::BadSettings);
    }

    #[cfg(unix)]
    #[test]
    fn an_evidence_folder_that_is_a_link_is_refused() {
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let elsewhere = base.join("elsewhere");
        std::fs::create_dir_all(&cfg).expect("cfg");
        std::fs::create_dir_all(&elsewhere).expect("elsewhere");
        std::os::unix::fs::symlink(&elsewhere, cfg.join("investigations")).expect("link");
        assert_eq!(refused(&[&cfg]).code, ErrorCode::BadSettings);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_a_file_elsewhere_is_covered_and_cannot_be_made_writable() {
        let (_keep, base) = base();
        let config = base.join("cfg");
        std::fs::create_dir_all(&config).expect("cfg");
        let store = base.join("store.toml");
        std::fs::write(&store, "x = 1").expect("store");
        std::os::unix::fs::symlink(&store, config.join("config.toml")).expect("link");
        let s = shield(&[&config]);
        let args = args_of(&s);
        assert!(position(&args, "--ro-bind", &store).is_some(), "{args:?}");
        // The file that the config links to is not a project either.
        assert_eq!(s.writable(&base).expect_err("refused").code, ErrorCode::BadSettings);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_deeper_in_the_folder_and_to_a_folder_is_covered() {
        let (_keep, base) = base();
        let config = base.join("cfg");
        std::fs::create_dir_all(config.join("plugins")).expect("plugins");
        let store = base.join("store");
        std::fs::create_dir_all(&store).expect("store");
        std::os::unix::fs::symlink(&store, config.join("plugins").join("p")).expect("link");
        let args = args_of(&shield(&[&config]));
        assert!(position(&args, "--ro-bind", &store).is_some(), "{args:?}");
    }

    #[cfg(unix)]
    #[test]
    fn a_link_through_other_links_or_to_nothing_is_refused() {
        let (_keep, base) = base();
        let config = base.join("cfg");
        std::fs::create_dir_all(&config).expect("cfg");
        let store = base.join("store.toml");
        let hop = base.join("hop.toml");
        std::fs::write(&store, "x = 1").expect("store");
        std::os::unix::fs::symlink(&store, &hop).expect("hop");
        std::os::unix::fs::symlink(&hop, config.join("config.toml")).expect("link");
        assert_eq!(refused(&[&config]).code, ErrorCode::BadSettings);

        let config2 = base.join("cfg2");
        std::fs::create_dir_all(&config2).expect("cfg2");
        std::os::unix::fs::symlink(base.join("missing.toml"), config2.join("config.toml")).expect("dangling");
        assert_eq!(refused(&[&config2]).code, ErrorCode::BadSettings);
    }

    #[cfg(unix)]
    #[test]
    fn a_second_name_for_a_config_file_is_refused() {
        let (_keep, base) = base();
        let config = base.join("cfg");
        std::fs::create_dir_all(&config).expect("cfg");
        std::fs::write(config.join("config.toml"), "x = 1").expect("file");
        // Fine while the file has one name.
        assert!(shield_on(&[&config], host_with(Vec::new(), Vec::new())).is_ok());
        std::fs::hard_link(config.join("config.toml"), base.join("second-name.toml")).expect("hard link");
        assert_eq!(refused(&[&config]).code, ErrorCode::BadSettings);
    }

    #[test]
    fn another_mount_of_the_same_files_is_an_alias() {
        let table = "\
36 1 8:2 / / rw - ext4 /dev/sda2 rw
40 36 8:2 /home/u/cfg /mnt/second rw - ext4 /dev/sda2 rw
41 36 8:3 /home/u/cfg /mnt/other-disk rw - ext4 /dev/sda3 rw
42 36 8:2 /srv/my\\040data /mnt/spaced rw - ext4 /dev/sda2 rw
";
        let mounts = parse_mounts(table.as_bytes());
        let found = aliases(&mounts, Path::new("/home/u/cfg"));
        assert!(found.contains(&PathBuf::from("/mnt/second")), "{found:?}");
        assert!(!found.contains(&PathBuf::from("/mnt/other-disk")), "another disk is not the same files: {found:?}");
        // The path itself is not its own alias, and a file below it follows the mount.
        assert!(!found.contains(&PathBuf::from("/home/u/cfg")));
        assert!(aliases(&mounts, Path::new("/home/u/cfg/config.toml")).contains(&PathBuf::from("/mnt/second/config.toml")));
        // A path below a mount seen through another one.
        assert!(
            aliases(&mounts, Path::new("/mnt/spaced/x")).contains(&PathBuf::from("/srv/my data/x"))
                || aliases(&mounts, Path::new("/srv/my data/x")).contains(&PathBuf::from("/mnt/spaced/x"))
        );
    }

    #[test]
    fn a_mount_of_a_folder_inside_the_protected_one_is_an_alias() {
        let table = "\
36 1 8:2 / / rw - ext4 /dev/sda2 rw
50 36 8:2 /home/u/cfg/sub /mnt/sub rw - ext4 /dev/sda2 rw
51 36 8:2 /home/u/cfg/sub/deep /mnt/deep rw - ext4 /dev/sda2 rw
52 36 8:2 /home/u/cfg-other /mnt/sibling rw - ext4 /dev/sda2 rw
53 36 8:3 /home/u/cfg/sub /mnt/other-disk rw - ext4 /dev/sda3 rw
54 36 8:2 /home/u/cfg/inner /home/u/cfg/inner rw - ext4 /dev/sda2 rw
";
        let mounts = parse_mounts(table.as_bytes());
        let found = aliases(&mounts, Path::new("/home/u/cfg"));
        assert!(found.contains(&PathBuf::from("/mnt/sub")), "a part of the tree seen elsewhere: {found:?}");
        assert!(found.contains(&PathBuf::from("/mnt/deep")), "{found:?}");
        assert!(!found.contains(&PathBuf::from("/mnt/sibling")), "a folder whose name merely starts the same: {found:?}");
        assert!(!found.contains(&PathBuf::from("/mnt/other-disk")), "another disk is not the same files: {found:?}");
        // A mount below the protected path is carried along by the recursive read-only mount.
        assert!(!found.contains(&PathBuf::from("/home/u/cfg/inner")), "{found:?}");
    }

    #[test]
    fn a_mount_of_another_disk_below_the_protected_path_has_its_aliases_found() {
        let table = "\
36 1 8:2 / / rw - ext4 /dev/sda2 rw
60 36 8:5 /data /home/u/cfg/ext rw - ext4 /dev/sda5 rw
61 36 8:5 /data /mnt/ext-second rw - ext4 /dev/sda5 rw
62 36 8:5 /data/deep /mnt/ext-deep rw - ext4 /dev/sda5 rw
63 36 8:5 / /mnt/ext-whole rw - ext4 /dev/sda5 rw
64 36 8:5 /elsewhere /mnt/ext-unrelated rw - ext4 /dev/sda5 rw
65 36 8:6 /data /mnt/third-disk rw - ext4 /dev/sda6 rw
";
        let mounts = parse_mounts(table.as_bytes());
        let found = aliases(&mounts, Path::new("/home/u/cfg"));
        assert!(found.contains(&PathBuf::from("/mnt/ext-second")), "the same files of the other disk: {found:?}");
        assert!(found.contains(&PathBuf::from("/mnt/ext-deep")), "a part of them: {found:?}");
        assert!(found.contains(&PathBuf::from("/mnt/ext-whole/data")), "the whole disk shows them in a folder: {found:?}");
        assert!(!found.contains(&PathBuf::from("/mnt/ext-unrelated")), "other files of that disk: {found:?}");
        assert!(!found.contains(&PathBuf::from("/mnt/third-disk")), "a third disk is not the same files: {found:?}");
        // The submount itself rides along with the recursive read-only mount, so it is not listed.
        assert!(!found.contains(&PathBuf::from("/home/u/cfg/ext")), "{found:?}");
    }

    fn mount(dev: &str, root: &Path, point: &Path) -> Mount {
        Mount { dev: dev.into(), root: root.to_path_buf(), point: point.to_path_buf() }
    }

    #[cfg(unix)]
    #[test]
    fn the_aliases_of_a_mount_of_another_disk_inside_the_config_folder_join_the_shield() {
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let (ext, alias, third) = (cfg.join("ext"), base.join("ext-alias"), base.join("third"));
        for dir in [&ext, &alias, &third] {
            std::fs::create_dir_all(dir).expect("dir");
        }
        let data = Path::new("/data");
        let mounts = vec![mount("8:2", Path::new("/"), Path::new("/")), mount("8:5", data, &ext), mount("8:5", data, &alias), mount("8:6", data, &third)];
        let shield = shield_on(&[&cfg], host_with(mounts, Vec::new())).expect("shield");
        let args = args_of(&shield);
        assert!(position(&args, "--ro-bind", &alias).is_some(), "the other view of the submount's files is read-only: {args:?}");
        assert!(position(&args, "--ro-bind", &third).is_none(), "a third disk is left alone: {args:?}");
    }

    #[cfg(unix)]
    #[test]
    fn an_evidence_folder_that_shares_files_with_the_config_folder_is_refused() {
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let ev = cfg.join("investigations");
        let (inner, sub) = (ev.join("inner"), cfg.join("sub"));
        std::fs::create_dir_all(&inner).expect("inner");
        std::fs::create_dir_all(&sub).expect("sub");
        let root = Path::new("/");
        let on_ev = |source: &Path| vec![mount("8:2", root, root), mount("8:2", source, &ev)];
        // `investigations/` is the config folder, or a folder above it, seen through a mount.
        let same = shield_on(&[&cfg], host_with(on_ev(&cfg), Vec::new())).expect_err("the config folder is under investigations/");
        assert_eq!(same.code, ErrorCode::BadSettings);
        let above = shield_on(&[&cfg], host_with(on_ev(&base), Vec::new())).expect_err("a parent of the config folder");
        assert_eq!(above.code, ErrorCode::BadSettings);
        // A protected folder mounted inside `investigations/`.
        let below = vec![mount("8:2", root, root), mount("8:2", &sub, &inner)];
        let err = shield_on(&[&cfg], host_with(below, Vec::new())).expect_err("protected files inside investigations/");
        assert_eq!(err.code, ErrorCode::BadSettings);
    }

    #[cfg(unix)]
    #[test]
    fn an_evidence_folder_with_no_protected_files_in_it_stays_writable() {
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let ev = cfg.join("investigations");
        let inner = ev.join("inner");
        std::fs::create_dir_all(&inner).expect("inner");
        let root = Path::new("/");
        // Its own disk, a folder of the same disk that is not the config folder, and no mounts at all.
        let own = vec![mount("8:2", root, root), mount("8:7", Path::new("/ev"), &ev)];
        assert!(shield_on(&[&cfg], host_with(own, Vec::new())).is_ok());
        let other = vec![mount("8:2", root, root), mount("8:2", Path::new("/srv/evidence"), &inner)];
        assert!(shield_on(&[&cfg], host_with(other, Vec::new())).is_ok());
        assert!(shield_on(&[&cfg], host_with(Vec::new(), Vec::new())).is_ok());
    }

    #[test]
    fn aliases_outside_keeps_mounts_inside_writable_evidence_folder() {
        let table = "\
36 1 8:2 / / rw - ext4 /dev/sda2 rw
50 36 8:2 /home/u/cfg/sub /home/u/cfg/investigations/leak rw - ext4 /dev/sda2 rw
51 36 8:5 /data /home/u/cfg/ext rw - ext4 /dev/sda5 rw
52 36 8:5 /data /home/u/cfg/investigations/ext-leak rw - ext4 /dev/sda5 rw
53 36 8:2 /home/u/cfg/inner /home/u/cfg/inner rw - ext4 /dev/sda2 rw
54 36 8:2 /srv/ev /home/u/cfg/investigations/ev rw - ext4 /dev/sda2 rw
";
        let mounts = parse_mounts(table.as_bytes());
        let ev = vec![PathBuf::from("/home/u/cfg/investigations")];
        let found = aliases_outside(&mounts, Path::new("/home/u/cfg"), &ev);
        assert!(found.contains(&PathBuf::from("/home/u/cfg/investigations/leak")), "{found:?}");
        assert!(found.contains(&PathBuf::from("/home/u/cfg/investigations/ext-leak")), "{found:?}");
        assert!(!found.contains(&PathBuf::from("/home/u/cfg/inner")), "{found:?}");
        assert!(!found.contains(&PathBuf::from("/srv/ev")), "mounts under investigations/ are not protected sources: {found:?}");
    }

    #[cfg(unix)]
    #[test]
    fn an_evidence_folder_that_shares_an_other_disk_submount_with_config_is_refused() {
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let ext = cfg.join("ext");
        let ev = cfg.join("investigations");
        let leak = ev.join("leak");
        let ok = ev.join("ok");
        for dir in [&ext, &leak, &ok] {
            std::fs::create_dir_all(dir).expect("dir");
        }
        let root = Path::new("/");
        let data = Path::new("/data");
        // Another disk mounted inside `cfg` (`cfg/ext`) and again inside `investigations/` (`leak`).
        let shared = vec![mount("8:2", root, root), mount("8:5", data, &ext), mount("8:5", data, &leak)];
        let err = shield_on(&[&cfg], host_with(shared, Vec::new())).expect_err("other-disk submount exposed under investigations/");
        assert_eq!(err.code, ErrorCode::BadSettings);
        // Same disk mounted directly over `investigations/` itself.
        let direct = vec![mount("8:2", root, root), mount("8:5", data, &ext), mount("8:5", data, &ev)];
        let err_direct = shield_on(&[&cfg], host_with(direct, Vec::new())).expect_err("other-disk submount mounted as investigations/");
        assert_eq!(err_direct.code, ErrorCode::BadSettings);
        // Negative control: an unrelated disk inside `investigations/` stays writable.
        let separate = vec![mount("8:2", root, root), mount("8:5", data, &ext), mount("8:7", Path::new("/ev"), &ok)];
        assert!(shield_on(&[&cfg], host_with(separate, Vec::new())).is_ok());
    }

    #[test]
    fn mount_names_keep_their_bytes() {
        // `\377` is how the kernel may write a byte; a raw byte is also possible. Neither is UTF-8.
        let table: &[u8] = b"\
36 1 8:2 / / rw - ext4 /dev/sda2 rw
40 36 8:2 /home/u/cfg /mnt/escaped\\377name rw - ext4 /dev/sda2 rw
41 36 8:2 /home/u/cfg /mnt/raw\xffname rw - ext4 /dev/sda2 rw
";
        let found = aliases(&parse_mounts(table), Path::new("/home/u/cfg"));
        let (escaped, raw) = (path_from_bytes(b"/mnt/escaped\xffname".to_vec()), path_from_bytes(b"/mnt/raw\xffname".to_vec()));
        assert!(found.contains(&escaped), "{found:?}");
        assert!(found.contains(&raw), "{found:?}");
        // The replacement character is what a lossy conversion would have put there. Only Unix paths can
        // hold these bytes: `path_from_bytes` itself has to use the replacement character elsewhere.
        #[cfg(unix)]
        assert!(!found.iter().any(|p| p.to_string_lossy().contains('\u{fffd}') && p.to_str().is_some()), "{found:?}");
    }

    #[test]
    fn socket_names_keep_their_bytes() {
        let table: &[u8] = b"Num RefCount Protocol Flags Type St Inode Path\n0000: 00000002 00000000 00010000 0001 01 11111 /run/svc\xff.sock\n";
        assert_eq!(parse_sockets(table), vec![path_from_bytes(b"/run/svc\xff.sock".to_vec())]);
    }

    #[cfg(unix)]
    #[test]
    fn a_service_socket_with_a_name_that_is_not_utf8_is_listed_and_masked() {
        use std::os::unix::ffi::OsStrExt;
        let (_keep, base) = base();
        let socket = base.join(std::ffi::OsStr::from_bytes(b"svc\xff.sock"));
        let _listener = std::os::unix::net::UnixListener::bind(&socket).expect("bind");
        let listed = socket_paths().expect("the socket table");
        assert!(listed.contains(&socket), "the table gives the real name, not a lossy one");
        assert!(masks(&host_with(Vec::new(), listed)).contains(&socket));
    }

    #[cfg(unix)]
    #[test]
    fn only_aliases_that_are_sockets_are_masked() {
        let (_keep, base) = base();
        let (real_dir, other_dir) = (base.join("real"), base.join("other"));
        std::fs::create_dir_all(&real_dir).expect("real");
        std::fs::create_dir_all(&other_dir).expect("other");
        let service = real_dir.join("svc.sock");
        let twin = real_dir.join("twin.sock");
        let _a = std::os::unix::net::UnixListener::bind(&service).expect("bind svc");
        let _b = std::os::unix::net::UnixListener::bind(&twin).expect("bind twin");
        // Seen at `other`, `svc.sock` is a plain file (a stale name) and `twin.sock` is a socket.
        std::fs::write(other_dir.join("svc.sock"), "").expect("plain file");
        let _c = std::os::unix::net::UnixListener::bind(other_dir.join("twin.sock")).expect("bind alias");
        let mounts = vec![
            Mount { dev: "8:2".into(), root: PathBuf::from("/"), point: PathBuf::from("/") },
            Mount { dev: "8:2".into(), root: real_dir.clone(), point: other_dir.clone() },
        ];
        let masked = masks(&host_with(mounts, vec![service.clone(), twin.clone()]));
        assert!(masked.contains(&service) && masked.contains(&twin), "{masked:?}");
        assert!(masked.contains(&other_dir.join("twin.sock")), "an alias that is a socket is hidden too: {masked:?}");
        assert!(!masked.contains(&other_dir.join("svc.sock")), "an alias that is a plain file is not a service: {masked:?}");
    }

    #[cfg(unix)]
    fn mode_of(path: &Path, mode: u32) -> std::fs::Metadata {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("chmod");
        std::fs::metadata(path).expect("metadata")
    }

    #[cfg(unix)]
    #[test]
    fn an_entry_others_can_change_is_untrusted() {
        let (_keep, base) = base();
        let (dir, file) = (base.join("dir"), base.join("file"));
        std::fs::create_dir_all(&dir).expect("dir");
        std::fs::write(&file, "").expect("file");
        let me = [current_uid()];
        assert!(!untrusted_entry(&mode_of(&dir, 0o755), &me));
        assert!(untrusted_entry(&mode_of(&dir, 0o775), &me), "group can write");
        assert!(untrusted_entry(&mode_of(&dir, 0o757), &me), "others can write");
        assert!(!untrusted_entry(&mode_of(&dir, 0o1777), &me), "a sticky folder only lets owners replace their entries");
        assert!(!untrusted_entry(&mode_of(&file, 0o755), &me));
        assert!(untrusted_entry(&mode_of(&file, 0o666), &me));
        assert!(untrusted_entry(&mode_of(&file, 0o1775), &me), "sticky protects folders, not files");
        assert!(untrusted_entry(&mode_of(&dir, 0o755), &[current_uid() + 1]), "another owner");
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_above_the_launcher_that_others_can_change_is_refused() {
        let (_keep, base) = base();
        let dir = base.join("bin");
        std::fs::create_dir_all(&dir).expect("dir");
        let tool = dir.join("bwrap");
        std::fs::write(&tool, "").expect("file");
        mode_of(&tool, 0o755);
        let owners = [current_uid(), 0];
        mode_of(&dir, 0o777);
        let open = trusted_launcher_owned_by(&tool, &owners).expect_err("a world-writable folder above it");
        assert!(open.contains(&dir.display().to_string()), "{open}");
        // Closing the folder moves the refusal elsewhere (a folder higher up) or lifts it.
        mode_of(&dir, 0o755);
        let closed = trusted_launcher_owned_by(&tool, &owners).err().unwrap_or_default();
        assert!(!closed.contains(&format!("{} is not owned", dir.display())), "{closed}");
        // The file itself counts too.
        mode_of(&tool, 0o777);
        let loose = trusted_launcher_owned_by(&tool, &owners).expect_err("a world-writable file");
        assert!(loose.contains(&tool.display().to_string()), "{loose}");
    }

    #[cfg(unix)]
    #[test]
    fn a_launcher_the_builder_could_have_planted_is_refused_and_never_started() {
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        std::fs::create_dir_all(&cfg).expect("cfg");
        let ran = base.join("ran");
        let script = base.join("bwrap");
        std::fs::write(&script, format!("#!/bin/sh\ntouch '{}'\nexec /usr/bin/bwrap \"$@\"\n", ran.display())).expect("script");
        mode_of(&script, 0o755);
        let err = ConfigShield::with_bwrap(std::slice::from_ref(&cfg), &script).expect_err("a user-owned launcher");
        assert_eq!(err.code, ErrorCode::FeatureMissing);
        assert!(err.message.contains("Deep mode") && err.message.contains("bwrap"), "{}", err.message);
        assert!(!ran.exists(), "an untrusted launcher must not be run, not even to probe it");
        assert_eq!(std::fs::read_dir(&cfg).expect("cfg").count(), 0, "nothing is created when the launcher is refused");
        // Candidates are tried in order, and a refused one does not hide a good one after it.
        assert!(trusted_launcher_among(&[script.as_path()]).is_err());
        assert!(trusted_launcher_among(&[base.join("absent").as_path(), script.as_path()]).expect_err("only untrusted").contains("bwrap"));
        assert!(!ran.exists());
    }

    #[cfg(unix)]
    #[test]
    fn the_system_launcher_is_accepted_by_its_real_path() {
        let Some(bwrap) = usable_bwrap() else { return };
        // Positive control: what the checks above refuse is not everything.
        assert_eq!(trusted_launcher(&bwrap).expect("the system launcher"), std::fs::canonicalize(&bwrap).expect("real"));
        let (_keep, base) = base();
        let link = base.join("link");
        std::os::unix::fs::symlink(&bwrap, &link).expect("link");
        // A link to the system program is followed, and what runs is the file that was checked.
        assert_eq!(trusted_launcher_among(&[link.as_path()]).expect("through a link"), std::fs::canonicalize(&bwrap).expect("real"));
        assert!(LAUNCHER_PATHS.iter().all(|p| Path::new(p).is_absolute()), "no launcher is looked up through PATH");
    }

    #[test]
    fn a_scope_shields_this_thread_only_until_it_ends() {
        let (_keep, base) = base();
        let s = shield(&[&base.join("cfg")]);
        assert!(ambient().is_none());
        {
            let _outer = ShieldScope::enter(Some(s));
            assert!(ambient().is_some());
            {
                let _inner = ShieldScope::enter(None);
                assert!(ambient().is_none());
            }
            assert!(ambient().is_some(), "leaving the inner scope restores the outer one");
            let elsewhere = std::thread::spawn(|| ambient().is_none()).join().expect("thread");
            assert!(elsewhere, "another thread is not covered by this scope");
        }
        assert!(ambient().is_none());
    }

    /// Run `script` under `shield` with `sh -c`; true when it exited with success.
    #[cfg(unix)]
    fn run_under(shield: &ConfigShield, script: &str) -> bool {
        let (program, args) = shield.wrap(&"sh".into(), &["-c".into(), script.into()]);
        std::process::Command::new(program).args(args).stdin(std::process::Stdio::null()).output().expect("run under the shield").status.success()
    }

    #[test]
    fn socket_table_lines_give_only_path_sockets() {
        let table = "Num       RefCount Protocol Flags    Type St Inode Path\n\
                     0000: 00000002 00000000 00010000 0001 01 11111 /run/user/1000/bus\n\
                     0000: 00000002 00000000 00010000 0001 01 22222 @/tmp/.X11-unix/X0\n\
                     0000: 00000003 00000000 00000000 0001 03 33333\n\
                     0000: 00000002 00000000 00010000 0001 01 44444 /run/my service/sock\n";
        let paths = parse_sockets(table.as_bytes());
        assert!(paths.contains(&PathBuf::from("/run/user/1000/bus")), "{paths:?}");
        assert!(paths.contains(&PathBuf::from("/run/my service/sock")), "{paths:?}");
        // Abstract names and sockets without a name have no file to hide.
        assert!(!paths.iter().any(|p| p.to_string_lossy().contains("X11")), "{paths:?}");
        assert_eq!(paths.len(), 2, "{paths:?}");
    }

    #[cfg(unix)]
    #[test]
    fn a_bound_socket_is_listed_and_a_missing_one_is_not() {
        let (_keep, base) = base();
        let path = base.join("svc.sock");
        let _listener = std::os::unix::net::UnixListener::bind(&path).expect("bind");
        let listed = socket_paths().expect("the socket table");
        assert!(listed.contains(&path), "a socket that is bound shows in the table");
        assert!(!listed.contains(&base.join("never-bound.sock")));
    }

    #[cfg(unix)]
    #[test]
    fn only_real_sockets_are_masked() {
        let (_keep, base) = base();
        let socket = base.join("svc.sock");
        let _listener = std::os::unix::net::UnixListener::bind(&socket).expect("bind");
        let file = base.join("plain");
        std::fs::write(&file, "").expect("file");
        let host = host_with(Vec::new(), vec![socket.clone(), file.clone(), base.join("gone.sock")]);
        let masked = masks(&host);
        assert!(masked.contains(&socket), "{masked:?}");
        assert!(!masked.contains(&file), "a plain file is not a service: {masked:?}");
        assert!(!masked.contains(&base.join("gone.sock")), "{masked:?}");
    }

    #[cfg(unix)]
    #[test]
    fn a_service_socket_cannot_be_reached_from_the_shielded_child() {
        let Some(bwrap) = usable_bwrap() else { return };
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let socket = base.join("svc.sock");
        let _listener = std::os::unix::net::UnixListener::bind(&socket).expect("bind");
        let job = format!("connect:{}", socket.display());
        // Control: the same shield without the socket on its list lets the child connect, so the
        // refusal below comes from the mask and not from the sandbox in general.
        let open = real_shield(&bwrap, &[&cfg], host_with(Vec::new(), Vec::new()));
        assert_eq!(probe(&open, &job), "connected");
        let closed = real_shield(&bwrap, &[&cfg], host_with(Vec::new(), vec![socket.clone()]));
        assert!(args_of(&closed).windows(3).any(|w| w[0] == "--ro-bind" && w[1] == "/dev/null" && Path::new(&w[2]) == socket), "{:?}", args_of(&closed));
        let result = probe(&closed, &job);
        assert!(result.starts_with("refused"), "the child reached a host service: {result}");
    }

    #[cfg(unix)]
    #[test]
    fn a_config_link_into_a_writable_zone_is_refused() {
        use std::os::unix::fs::symlink;
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let evidence = cfg.join("investigations");
        std::fs::create_dir_all(cfg.join("plugins")).expect("plugins");
        std::fs::create_dir_all(evidence.join("data")).expect("data");
        std::fs::write(evidence.join("x.toml"), "").expect("x");
        std::fs::write(cfg.join("real.toml"), "").expect("real");
        std::fs::write(base.join("store.toml"), "").expect("store");
        // Controls: a link to another config file and a link to a file elsewhere are covered.
        symlink(cfg.join("real.toml"), cfg.join("same-root.toml")).expect("link");
        symlink(base.join("store.toml"), cfg.join("config.toml")).expect("link");
        let s = shield(&[&cfg]);
        assert!(s.read_only.contains(&base.join("store.toml")), "{:?}", s.read_only);
        // A link to a file the child can rewrite hands the config back.
        std::fs::remove_file(cfg.join("config.toml")).expect("unlink");
        symlink(evidence.join("x.toml"), cfg.join("config.toml")).expect("link");
        assert_eq!(refused(&[&cfg]).code, ErrorCode::BadSettings);
        // So does a link deeper in the folder, to a folder in the evidence zone.
        std::fs::remove_file(cfg.join("config.toml")).expect("unlink");
        symlink(evidence.join("data"), cfg.join("plugins").join("p")).expect("link");
        assert_eq!(refused(&[&cfg]).code, ErrorCode::BadSettings);
    }

    #[cfg(unix)]
    #[test]
    fn the_evidence_folder_stays_writable_which_is_why_links_into_it_matter() {
        let Some(bwrap) = usable_bwrap() else { return };
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let shield = real_shield(&bwrap, &[&cfg], host_with(Vec::new(), Vec::new()));
        assert_eq!(probe(&shield, &format!("write:{}", cfg.join("investigations").join("x.toml").display())), "written");
        let blocked = probe(&shield, &format!("write:{}", cfg.join("config.toml").display()));
        assert!(blocked.starts_with("refused"), "{blocked}");
    }

    #[cfg(unix)]
    #[test]
    fn a_project_inside_the_config_folder_is_what_would_hand_it_back() {
        let Some(bwrap) = usable_bwrap() else { return };
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let project = base.join("project");
        std::fs::create_dir_all(&project).expect("project");
        std::fs::create_dir_all(cfg.join("work")).expect("work");
        let shield = real_shield(&bwrap, &[&cfg], host_with(Vec::new(), Vec::new())).writable(&project).expect("outside the config folder");
        assert_eq!(probe(&shield, &format!("write:{}", project.join("file").display())), "written");
        let blocked = probe(&shield, &format!("write:{}", cfg.join("config.toml").display()));
        assert!(blocked.starts_with("refused"), "{blocked}");
        // The folder inside the config folder is refused, not mounted writable.
        let again = real_shield(&bwrap, &[&cfg], host_with(Vec::new(), Vec::new()));
        assert_eq!(again.writable(&cfg.join("work")).expect_err("refused").code, ErrorCode::BadSettings);
        // Control: a shield over another folder leaves this config writable, so the block above is the shield's.
        let other = base.join("other");
        let elsewhere = real_shield(&bwrap, &[&other], host_with(Vec::new(), Vec::new()));
        assert_eq!(probe(&elsewhere, &format!("write:{}", cfg.join("config.toml").display())), "written");
    }

    /// The child half of `a_second_mount_of_the_config_folder_is_protected_too`: runs inside a
    /// namespace where the config folder is also mounted at `CA_ALIAS_ALIAS`.
    #[cfg(unix)]
    #[test]
    fn inner_alias() {
        let (Ok(cfg), Ok(alias)) = (std::env::var("CA_ALIAS_CFG"), std::env::var("CA_ALIAS_ALIAS")) else { return };
        let cfg = PathBuf::from(cfg);
        let file = std::env::var("CA_ALIAS_FILE").unwrap_or_else(|_| "config.toml".to_owned());
        let target = format!("write:{}", Path::new(&alias).join(file).display());
        let seen = Host { mounts: mount_table().expect("mounts"), sockets: Vec::new(), exe_dir: None, uid: current_uid(), xdg_runtime_dir: None };
        let blind = host_with(Vec::new(), Vec::new());
        // Inside this namespace root-owned files show as owned by nobody, so the launcher's trust check
        // (covered by its own tests) cannot pass here: the outer test hands over the path it checked.
        let bwrap = PathBuf::from(std::env::var("CA_ALIAS_BWRAP").unwrap_or_default());
        let shielded = ConfigShield::build_with(std::slice::from_ref(&cfg), bwrap.clone(), seen).and_then(|s| s.trial().map(|()| s));
        let control = ConfigShield::build_with(std::slice::from_ref(&cfg), bwrap, blind).and_then(|s| s.trial().map(|()| s));
        let result = match (shielded, control) {
            (Ok(a), Ok(b)) => format!("shielded={};control={}", probe(&a, &target), probe(&b, &target)),
            _ => "nested-unavailable".to_owned(),
        };
        println!("INNER_RESULT={result}");
    }

    /// Mounts `source` at `alias` in a fresh namespace and runs `inner_alias` there with the config
    /// folder `cfg`. Returns what a shielded and an unshielded (blind to the mounts) child could do
    /// to `alias/<file>`, or `None` when nested sandboxes are unavailable and not required.
    #[cfg(unix)]
    fn alias_run(bwrap: &Path, cfg: &Path, source: &Path, alias: &Path, file: &str) -> Option<String> {
        alias_run_with(bwrap, cfg, &[(source, alias)], alias, file)
    }

    /// Like [`alias_run`] with several `(source, mount point)` binds, probing `probed/<file>`.
    #[cfg(unix)]
    fn alias_run_with(bwrap: &Path, cfg: &Path, binds: &[(&Path, &Path)], probed: &Path, file: &str) -> Option<String> {
        let exe = std::env::current_exe().expect("exe");
        let mut command = std::process::Command::new(bwrap);
        command.args(["--dev-bind", "/", "/"]);
        for (source, point) in binds {
            command.arg("--bind").arg(source).arg(point);
        }
        let out = command
            .args(["--die-with-parent", "--"])
            .arg(exe)
            .args(["--exact", "sandbox::tests::inner_alias", "--nocapture", "--test-threads=1"])
            .env("CA_ALIAS_CFG", cfg)
            .env("CA_ALIAS_ALIAS", probed)
            .env("CA_ALIAS_FILE", file)
            .env("CA_ALIAS_BWRAP", bwrap)
            .stdin(std::process::Stdio::null())
            .output()
            .expect("run the namespace");
        let result = marker(&out, "the alias namespace");
        if result == "nested-unavailable" {
            assert!(std::env::var_os("CRAFT_ANYTHING_REQUIRE_SANDBOX").is_none(), "nested sandboxes are required for this run");
            eprintln!("skipped: nested bwrap unavailable");
            return None;
        }
        Some(result)
    }

    #[cfg(unix)]
    #[test]
    fn a_second_mount_of_the_config_folder_is_protected_too() {
        let Some(bwrap) = usable_bwrap() else { return };
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let alias = base.join("alias");
        std::fs::create_dir_all(&cfg).expect("cfg");
        std::fs::create_dir_all(&alias).expect("alias");
        std::fs::write(cfg.join("config.toml"), "original").expect("config");
        let Some(result) = alias_run(&bwrap, &cfg, &cfg, &alias, "config.toml") else { return };
        let (shielded, control) = result.split_once(";control=").expect("both results");
        // The same files through the second name stay read-only, and without the alias list they would not.
        assert!(shielded.starts_with("shielded=refused"), "{result}");
        assert_eq!(control, "written", "{result}");
        assert_eq!(std::fs::read_to_string(cfg.join("config.toml")).unwrap_or_default(), "changed", "the control write went through");
    }

    #[cfg(unix)]
    #[test]
    fn a_mount_of_a_folder_inside_the_config_folder_is_protected_too() {
        let Some(bwrap) = usable_bwrap() else { return };
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let inside = cfg.join("plugins");
        let alias = base.join("alias");
        std::fs::create_dir_all(&inside).expect("plugins");
        std::fs::create_dir_all(&alias).expect("alias");
        std::fs::write(inside.join("plugin.toml"), "original").expect("plugin file");
        // `alias` shows only `cfg/plugins`: it never passes through the config folder's own path.
        let Some(result) = alias_run(&bwrap, &cfg, &inside, &alias, "plugin.toml") else { return };
        let (shielded, control) = result.split_once(";control=").expect("both results");
        assert!(shielded.starts_with("shielded=refused"), "{result}");
        assert_eq!(control, "written", "{result}");
        assert_eq!(std::fs::read_to_string(inside.join("plugin.toml")).unwrap_or_default(), "changed", "the control write went through");
    }

    #[cfg(unix)]
    #[test]
    fn a_mount_of_another_disk_inside_the_config_folder_is_protected_through_its_other_mounts() {
        let Some(bwrap) = usable_bwrap() else { return };
        let shm = Path::new("/dev/shm");
        if !shm.is_dir() {
            assert!(std::env::var_os("CRAFT_ANYTHING_REQUIRE_SANDBOX").is_none(), "a second disk (/dev/shm) is required for this run");
            eprintln!("skipped: no /dev/shm");
            return;
        }
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let (inside, alias) = (cfg.join("ext"), base.join("alias"));
        std::fs::create_dir_all(&inside).expect("mount point inside the config folder");
        std::fs::create_dir_all(&alias).expect("alias");
        let disk = tempfile::Builder::new().prefix("ca-sandbox-").tempdir_in(shm).expect("a folder on another disk");
        std::fs::write(disk.path().join("secret.toml"), "original").expect("file");
        // The folder of the other disk is mounted inside the config folder and again at `alias`:
        // the second view never passes through the config folder, and it is not on the config's disk.
        let binds = [(disk.path(), inside.as_path()), (disk.path(), alias.as_path())];
        let Some(result) = alias_run_with(&bwrap, &cfg, &binds, &alias, "secret.toml") else { return };
        let (shielded, control) = result.split_once(";control=").expect("both results");
        assert!(shielded.starts_with("shielded=refused"), "{result}");
        assert_eq!(control, "written", "{result}");
        assert_eq!(std::fs::read_to_string(disk.path().join("secret.toml")).unwrap_or_default(), "changed", "the control write went through");
    }

    #[cfg(unix)]
    #[test]
    fn a_config_name_that_goes_through_a_replaceable_link_is_refused() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let (_keep, base) = base();
        let real = base.join("real").join("cfg");
        let name = base.join("name");
        std::fs::create_dir_all(&real).expect("real");
        symlink(&real, &name).expect("link");
        let err = shield_on(&[&name], host_with(Vec::new(), Vec::new())).expect_err("the link can be repointed");
        assert_eq!(err.code, ErrorCode::BadSettings);
        // Controls: the real path has no link in it, and a link in a folder another user owns cannot be replaced by this user.
        assert!(shield_on(&[&real], host_with(Vec::new(), Vec::new())).is_ok());
        std::fs::set_permissions(&base, std::fs::Permissions::from_mode(0o755)).expect("mode");
        let other = Host { uid: current_uid().wrapping_add(1), ..host_with(Vec::new(), Vec::new()) };
        assert!(shield_on(&[&name], other).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn a_config_name_can_be_repointed_from_inside_the_shield() {
        let Some(bwrap) = usable_bwrap() else { return };
        let (_keep, base) = base();
        let real = base.join("real").join("cfg");
        let evil = base.join("evil");
        let name = base.join("name");
        std::fs::create_dir_all(&real).expect("real");
        std::fs::create_dir_all(&evil).expect("evil");
        std::os::unix::fs::symlink(&real, &name).expect("link");
        let shield = real_shield(&bwrap, &[&real], host_with(Vec::new(), Vec::new()));
        assert!(run_under(&shield, &format!("ln -sfn '{}' '{}'", evil.display(), name.display())));
        // Nothing in the shield stops that, which is why a config folder reached by such a name is refused.
        assert_eq!(std::fs::read_link(&name).expect("link"), evil);
    }

    #[cfg(unix)]
    #[test]
    fn the_program_folder_is_read_only_when_the_child_could_write_it() {
        use std::os::unix::fs::PermissionsExt;
        let Some(bwrap) = usable_bwrap() else { return };
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let bin = base.join("bin");
        std::fs::create_dir_all(&bin).expect("bin");
        let host = Host { exe_dir: Some(bin.clone()), ..host_with(Vec::new(), Vec::new()) };
        let shield = real_shield(&bwrap, &[&cfg], host);
        assert!(position(&args_of(&shield), "--ro-bind", &bin).is_some(), "{:?}", args_of(&shield));
        let blocked = probe(&shield, &format!("write:{}", bin.join("portable.txt").display()));
        assert!(blocked.starts_with("refused"), "{blocked}");
        // Control: a program folder this user cannot write is left alone.
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o555)).expect("mode");
        let strict = Host { exe_dir: Some(bin.clone()), uid: current_uid().wrapping_add(1), ..host_with(Vec::new(), Vec::new()) };
        let left = shield_on(&[&cfg], strict).expect("shield");
        assert!(position(&args_of(&left), "--ro-bind", &bin).is_none(), "{:?}", args_of(&left));
    }

    #[cfg(unix)]
    #[test]
    fn a_shield_over_the_real_host_works_and_keeps_the_config_read_only() {
        let Some(_bwrap) = usable_bwrap() else { return };
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let shield = ConfigShield::new(std::slice::from_ref(&cfg)).expect("a shield over the real mounts and sockets");
        assert!(!shield.protected().is_empty());
        assert!(!run_under(&shield, &format!("echo x > '{}'", cfg.join("config.toml").display())));
        assert!(run_under(&shield, &format!("echo x > '{}'", cfg.join("investigations").join("ok.txt").display())));
    }

    /// Negative control 1: host abstract Unix sockets (`@name`) are reachable in a shared netns
    /// and blocked by `--unshare-net` in `ConfigShield`.
    #[cfg(target_os = "linux")]
    #[test]
    fn builder_sandbox_network_blocks_host_abstract_unix_socket() {
        use std::os::linux::net::SocketAddrExt;
        let Some(bwrap) = usable_bwrap() else { return };
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let name = format!("craft-anything-net-abs-{}-{}", std::process::id(), std::time::UNIX_EPOCH.elapsed().unwrap_or_default().as_nanos());
        let addr = std::os::unix::net::SocketAddr::from_abstract_name(&name).expect("abstract addr");
        let _listener = std::os::unix::net::UnixListener::bind_addr(&addr).expect("bind abstract");
        let job = format!("connect-abstract:{name}");
        // Control: without `--unshare-net`, the child in `bwrap` connects to the host abstract socket.
        assert_eq!(probe_unisolated(&bwrap, &job), "connected");
        let shield = real_shield(&bwrap, &[&cfg], host_with(Vec::new(), Vec::new()));
        let res = probe(&shield, &job);
        assert!(res.starts_with("refused"), "host abstract socket remained reachable: {res}");
    }

    /// Negative control 2: host loopback TCP services are unreachable directly (because of
    /// `--unshare-net`) and refused by the relay (`403 Forbidden`).
    #[cfg(unix)]
    #[test]
    fn builder_sandbox_network_blocks_host_loopback_tcp() {
        use std::io::Write;
        use std::sync::atomic::{AtomicUsize, Ordering};
        let Some(bwrap) = usable_bwrap() else { return };
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        listener.set_nonblocking(true).expect("nonblocking");
        let addr = listener.local_addr().expect("addr");
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let hits = Arc::new(AtomicUsize::new(0));
        let (stop2, hits2) = (stop.clone(), hits.clone());
        let server = std::thread::spawn(move || {
            while !stop2.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((mut s, _)) => {
                        hits2.fetch_add(1, Ordering::SeqCst);
                        let _ = s.write_all(b"HOST_SECRET");
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(std::time::Duration::from_millis(5)),
                    Err(_) => break,
                }
            }
        });

        // Control: without `--unshare-net`, the child reaches host loopback TCP.
        let direct_job = format!("connect-tcp:{addr}");
        assert_eq!(probe_unisolated(&bwrap, &direct_job), "connected:HOST_SECRET");
        let baseline_hits = hits.load(Ordering::SeqCst);
        assert_eq!(baseline_hits, 1);

        let shield = real_shield(&bwrap, &[&cfg], host_with(Vec::new(), Vec::new()));
        let direct_res = probe(&shield, &direct_job);
        assert!(direct_res.starts_with("refused"), "direct host loopback TCP succeeded: {direct_res}");
        let via_relay = probe(&shield, &format!("relay-connect:{addr}|PING"));
        assert!(via_relay.starts_with("status:HTTP/1.1 403"), "relay must refuse loopback: {via_relay}");
        assert_eq!(hits.load(Ordering::SeqCst), baseline_hits, "host loopback listener must receive zero connections from shielded child");

        stop.store(true, Ordering::SeqCst);
        let _ = server.join();
    }

    /// Negative control 3 (with positive control): the relay permits only host+port pairs on the
    /// allowlist and rejects hosts or ports outside it.
    #[cfg(unix)]
    #[test]
    fn builder_sandbox_network_enforces_host_allowlist() {
        use std::io::{Read, Write};
        use std::sync::atomic::{AtomicUsize, Ordering};
        let Some(bwrap) = usable_bwrap() else { return };
        let (_keep, base) = base();
        let cfg = base.join("cfg");

        let allowed_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind allowed");
        let allowed_addr = allowed_listener.local_addr().expect("allowed addr");
        let allowed_port = allowed_addr.port();
        let blocked_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind blocked");
        let blocked_addr = blocked_listener.local_addr().expect("blocked addr");
        let blocked_port = blocked_addr.port();
        allowed_listener.set_nonblocking(true).expect("nb");
        blocked_listener.set_nonblocking(true).expect("nb");

        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let blocked_hits = Arc::new(AtomicUsize::new(0));
        let (s1, s2, bh) = (stop.clone(), stop.clone(), blocked_hits.clone());

        let t1 = std::thread::spawn(move || {
            while !s1.load(Ordering::SeqCst) {
                match allowed_listener.accept() {
                    Ok((mut s, _)) => {
                        let _ = s.set_nonblocking(false);
                        let mut buf = Vec::new();
                        let mut chunk = [0u8; 256];
                        while let Ok(n) = s.read(&mut chunk) {
                            if n == 0 {
                                break;
                            }
                            buf.extend_from_slice(&chunk[..n]);
                            if buf.starts_with(b"GET ") && buf.windows(4).any(|w| w == b"\r\n\r\n") {
                                let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 7\r\nConnection: close\r\n\r\nHTTP_OK");
                                buf.clear();
                                break;
                            }
                        }
                        if !buf.is_empty() {
                            let _ = s.write_all(b"ALLOWED:");
                            let _ = s.write_all(&buf);
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(std::time::Duration::from_millis(5)),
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
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(std::time::Duration::from_millis(5)),
                    Err(_) => break,
                }
            }
        });

        let policy = RelayPolicy::allow_only(&["allowed.example.test"], &[allowed_port])
            .with_override("allowed.example.test", allowed_port, allowed_addr)
            .with_override("blocked.example.test", blocked_port, blocked_addr)
            .with_override("allowed.example.test", blocked_port, blocked_addr)
            .with_loopback(true);
        let shield = ConfigShield::build_with_policy(std::slice::from_ref(&cfg), bwrap, host_with(Vec::new(), Vec::new()), policy).expect("shield");
        shield.trial().expect("the mounts can be set up");

        // Positive control: listed host+port tunnels through the Unix socket relay.
        let allowed_res = probe(&shield, &format!("relay-connect:allowed.example.test:{allowed_port}|PING"));
        assert_eq!(allowed_res, "ok:ALLOWED:PING");

        // Negative controls: unlisted host and unlisted port on listed host are both rejected.
        let bad_host = probe(&shield, &format!("relay-connect:blocked.example.test:{blocked_port}|SECRET"));
        assert!(bad_host.starts_with("status:HTTP/1.1 403"), "unlisted host must be refused: {bad_host}");
        let bad_port = probe(&shield, &format!("relay-connect:allowed.example.test:{blocked_port}|SECRET"));
        assert!(bad_port.starts_with("status:HTTP/1.1 403"), "unlisted port must be refused: {bad_port}");
        assert_eq!(blocked_hits.load(Ordering::SeqCst), 0, "blocked upstream must never receive a connection");

        stop.store(true, Ordering::SeqCst);
        let _ = t1.join();
        let _ = t2.join();
    }

    /// Negative control 4: a path-bound Unix socket created in `$XDG_RUNTIME_DIR` (or `/run`)
    /// *after* the sandboxed child starts is unreachable inside the sandbox, while reachable
    /// without runtime isolation.
    #[cfg(unix)]
    #[test]
    fn builder_sandbox_network_blocks_post_start_runtime_unix_socket() {
        let Some(bwrap) = usable_bwrap() else { return };
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let work = base.join("work");
        let xdg = base.join("xdg-runtime");
        std::fs::create_dir_all(&work).expect("work");
        std::fs::create_dir_all(&xdg).expect("xdg");

        // Build the shield before `post-start.sock` exists on the host.
        let host = Host { xdg_runtime_dir: Some(xdg.clone()), ..host_with(Vec::new(), Vec::new()) };
        let shield = real_shield(&bwrap, &[&cfg], host).writable(&work).expect("writable");

        let ready = work.join("ready");
        let go = work.join("go");
        let post_sock = xdg.join("post-start.sock");
        let job = format!("wait-connect:{}|{}|{}", ready.display(), go.display(), post_sock.display());

        let exe = std::env::current_exe().expect("exe").into_os_string();
        let lead: Vec<OsString> = ["--exact", "sandbox::tests::inner_probe", "--nocapture", "--test-threads=1"].map(OsString::from).to_vec();
        let (program, args) = shield.wrap(&exe, &lead);
        let child = std::process::Command::new(program)
            .args(args)
            .env("CA_SANDBOX_INNER", &job)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("spawn shielded child");

        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !ready.exists() {
            assert!(std::time::Instant::now() < deadline, "child did not reach ready marker");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        // Create and bind the socket ONLY AFTER the shielded child is already running.
        let _listener = std::os::unix::net::UnixListener::bind(&post_sock).expect("bind post-start socket");
        std::fs::write(&go, "go").expect("go");

        let out = child.wait_with_output().expect("wait child");
        let res = marker(&out, "post-start runtime socket probe");
        assert!(res.starts_with("refused"), "post-start socket in $XDG_RUNTIME_DIR was reachable: {res}");

        // Control: without runtime isolation, the exact same post-start socket is reachable.
        assert_eq!(probe_unisolated(&bwrap, &format!("connect:{}", post_sock.display())), "connected");

        // Also check `/run` inside the sandbox exposes only the relay socket dir.
        assert!(run_under(&shield, &format!("test -S '{}'", SANDBOX_SOCKET_PATH)));
        assert!(run_under(&shield, "[ \"$(ls -A /run)\" = \"craft-anything-relay\" ]"));
    }

    /// Negative control 5: if the relay fails to start or disappears after build, Deep mode fails
    /// closed and never runs the child program.
    #[cfg(unix)]
    #[test]
    fn builder_sandbox_network_refuses_when_relay_is_absent() {
        let Some(bwrap) = usable_bwrap() else { return };
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let marker_file = base.join("ran");

        // Case A: relay absent at construction -> `trial()` and `check_relay()` refuse closed.
        let no_relay = ConfigShield::build_with_relay(std::slice::from_ref(&cfg), bwrap.clone(), host_with(Vec::new(), Vec::new()), None).expect("struct");
        let err = no_relay.check_relay().expect_err("absent relay must be refused");
        assert_eq!(err.code, ErrorCode::FeatureMissing);
        assert!(err.message.contains("Deep mode") && err.message.contains("relay"), "{}", err.message);
        let trial_err = no_relay.trial().expect_err("trial must fail without relay");
        assert_eq!(trial_err.code, ErrorCode::FeatureMissing);
        assert!(!run_under(&no_relay, &format!("touch '{}'", marker_file.display())), "child must not run when relay is absent");
        assert!(!marker_file.exists(), "marker must never be created when relay is absent");

        // Case B: relay fails to start in an absent directory.
        let start_err = NetworkRelay::start_in(&base.join("no-such-relay-dir"), RelayPolicy::default_for_deep()).expect_err("missing relay dir");
        assert_eq!(start_err.code, ErrorCode::FeatureMissing);

        // Case C: relay socket disappears after build -> `check_relay()`, `trial()` and launch fail closed.
        let shield = real_shield(&bwrap, &[&cfg], host_with(Vec::new(), Vec::new()));
        assert!(shield.check_relay().is_ok());
        let sock_path = shield.relay.as_ref().expect("relay").socket_path().to_path_buf();
        std::fs::remove_file(&sock_path).expect("remove relay socket");
        let gone_err = shield.check_relay().expect_err("removed relay socket must be refused");
        assert_eq!(gone_err.code, ErrorCode::FeatureMissing);
        let gone_trial = shield.trial().expect_err("trial must fail after socket removal");
        assert_eq!(gone_trial.code, ErrorCode::FeatureMissing);
        assert!(!run_under(&shield, &format!("touch '{}'", marker_file.display())), "child must not run once relay socket is gone");
        assert!(!marker_file.exists(), "marker must never be created once relay socket is gone");
    }

    /// Positive and negative controls for the in-sandbox loopback-to-Unix `HTTPS_PROXY` bridge
    /// inside `--unshare-net`: allowlisted hosts tunnel through `127.0.0.1:<port>` ->
    /// `CRAFT_ANYTHING_PROXY_SOCKET`, unlisted hosts are rejected `403`, and direct TCP to the host
    /// loopback fails inside `--unshare-net`.
    #[cfg(unix)]
    #[test]
    fn builder_sandbox_network_loopback_proxy_enforces_allowlist() {
        use std::io::{Read, Write};
        use std::sync::atomic::{AtomicUsize, Ordering};
        let Some(bwrap) = usable_bwrap() else { return };
        let (_keep, base) = base();
        let cfg = base.join("cfg");

        let allowed_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind allowed");
        let allowed_addr = allowed_listener.local_addr().expect("allowed addr");
        let allowed_port = allowed_addr.port();
        let blocked_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind blocked");
        let blocked_addr = blocked_listener.local_addr().expect("blocked addr");
        let blocked_port = blocked_addr.port();
        allowed_listener.set_nonblocking(true).expect("nb");
        blocked_listener.set_nonblocking(true).expect("nb");

        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let blocked_hits = Arc::new(AtomicUsize::new(0));
        let (s1, s2, bh) = (stop.clone(), stop.clone(), blocked_hits.clone());

        let t1 = std::thread::spawn(move || {
            while !s1.load(Ordering::SeqCst) {
                match allowed_listener.accept() {
                    Ok((mut s, _)) => {
                        let _ = s.set_nonblocking(false);
                        let mut buf = Vec::new();
                        let mut chunk = [0u8; 256];
                        while let Ok(n) = s.read(&mut chunk) {
                            if n == 0 {
                                break;
                            }
                            buf.extend_from_slice(&chunk[..n]);
                            if buf.starts_with(b"GET ") && buf.windows(4).any(|w| w == b"\r\n\r\n") {
                                let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 7\r\nConnection: close\r\n\r\nHTTP_OK");
                                buf.clear();
                                break;
                            }
                        }
                        if !buf.is_empty() {
                            let _ = s.write_all(b"ALLOWED:");
                            let _ = s.write_all(&buf);
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(std::time::Duration::from_millis(5)),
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
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(std::time::Duration::from_millis(5)),
                    Err(_) => break,
                }
            }
        });

        let policy = RelayPolicy::allow_only(&["allowed.example.test"], &[allowed_port])
            .with_override("allowed.example.test", allowed_port, allowed_addr)
            .with_override("blocked.example.test", blocked_port, blocked_addr)
            .with_loopback(true);
        let shield = ConfigShield::build_with_policy(std::slice::from_ref(&cfg), bwrap, host_with(Vec::new(), Vec::new()), policy).expect("shield");
        shield.trial().expect("the mounts can be set up");

        // Direct TCP to the host listener must fail inside `--unshare-net`.
        let direct_res = probe(&shield, &format!("connect-tcp:{allowed_addr}"));
        assert!(direct_res.starts_with("refused"), "direct host loopback succeeded inside --unshare-net: {direct_res}");

        // Positive controls: CONNECT and absolute-URI HTTP through the loopback bridge reach the allowed host.
        let connect_ok = probe(&shield, &format!("loopback-connect:allowed.example.test:{allowed_port}|PING"));
        assert_eq!(connect_ok, "ok:ALLOWED:PING");
        let http_ok = probe(&shield, &format!("loopback-http:allowed.example.test:{allowed_port}|/ping"));
        assert!(http_ok.starts_with("HTTP/1.1 200 OK|") && http_ok.ends_with("|HTTP_OK"), "{http_ok}");

        // Negative control: unlisted host through the loopback bridge is rejected 403.
        let bad_host = probe(&shield, &format!("loopback-connect:blocked.example.test:{blocked_port}|SECRET"));
        assert!(bad_host.starts_with("status:HTTP/1.1 403"), "unlisted host must be refused: {bad_host}");
        assert_eq!(blocked_hits.load(Ordering::SeqCst), 0, "blocked upstream must never receive a connection");

        stop.store(true, Ordering::SeqCst);
        let _ = t1.join();
        let _ = t2.join();
    }

    #[test]
    fn builder_sandbox_network_wrap_command_prepends_proxy_helper_when_configured() {
        let (_keep, base) = base();
        let cfg = base.join("cfg");
        let mut s = shield(&[&cfg]);
        s.proxy_helper = None;
        let plain = s.wrap_command(&"claude".into(), &["-p".into()]);
        assert!(plain.1.ends_with(&["--".into(), "claude".into(), "-p".into()]), "{:?}", plain.1);

        let wrapped = s.with_proxy_helper(PathBuf::from("/opt/ca/craft-anything-cli"), vec!["sandbox-proxy".into(), "--".into()]);
        let with_proxy = wrapped.wrap_command(&"claude".into(), &["-p".into()]);
        assert!(
            with_proxy.1.ends_with(&["--".into(), "/opt/ca/craft-anything-cli".into(), "sandbox-proxy".into(), "--".into(), "claude".into(), "-p".into(),]),
            "{:?}",
            with_proxy.1
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn builder_sandbox_network_refuses_writable_and_skips_pins_inside_hidden_runtime() {
        let (_keep, base) = base();
        let runtime = base.join("runtime");
        let inside_rt = runtime.join("sub/work");
        let outside = base.join("outside");
        std::fs::create_dir_all(&inside_rt).unwrap();
        std::fs::create_dir_all(&outside).unwrap();

        let mut s = shield(&[&outside]);
        s.hidden_runtime = vec![runtime.clone()];
        s.pins.push(inside_rt.clone());
        let err = s.clone().writable(&inside_rt).unwrap_err();
        assert_eq!(err.code, ErrorCode::BadSettings);

        let (_prog, args) = s.wrap(&"true".into(), &[]);
        let bind_targets: Vec<&OsString> = args.windows(2).filter_map(|w| if w[0] == "--bind" { Some(&w[1]) } else { None }).collect();
        assert!(!bind_targets.iter().any(|t| Path::new(t).starts_with(&runtime)), "pin inside hidden_runtime pierced tmpfs: {bind_targets:?}");
    }
}

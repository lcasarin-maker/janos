//! Keeps a child process away from the operator's config folder.
//!
//! The tool-level guard only sees what goes through `Engine::call`. A builder in Deep mode also
//! runs programs of its own (a build command, an agent CLI, a check, a screenshot helper), and
//! those could write `config.toml` or `config.pending.toml` directly and make the app run a
//! command the next time it loads its settings. A [`ConfigShield`] closes that route: the child is
//! started through `bwrap` with the config folder mounted read-only, so the write fails with
//! `EROFS` whatever path or link the program uses to reach it.
//!
//! What the shield mounts read-only, so the invariant "the child cannot change what the app reads
//! as settings" holds:
//!
//! - every config folder (each one keeps its own identity, also when it sits inside another);
//! - every other mount of the same files (a bind mount of the folder at a second path), read from
//!   the mount table;
//! - the target of every link inside a config folder that leaves it (a dotfile manager links
//!   `config.toml` to its own store), at any depth;
//! - every folder above those paths is bound onto itself first, so it becomes a mount point and
//!   cannot be renamed away to put a fake config folder in its place.
//!
//! The shield refuses to start when it cannot keep that promise: a hard link to a config file (the
//! inode is the same through any mount), a link that goes through other links or dangles (the child
//! could repoint the middle one), a link target that holds the home folder, or an evidence folder
//! that is itself a link.
//!
//! Only `investigations/` stays writable (the MCP child saves its evidence there), plus the paths
//! the caller names with [`ConfigShield::writable`] (the project the builder is working on). A
//! writable path that holds any protected path is refused.
//!
//! The child also loses the sockets of the services that start processes outside the sandbox on
//! the user's behalf: the session bus, the user's systemd manager and the container engines. They
//! are replaced by an empty file or folder, so the builder's programs cannot ask them to run
//! something unshielded. A service listening in the abstract socket namespace is not hidden (the
//! network is not unshared), and that stays a known limit.
//!
//! There is no fallback: when the sandbox cannot be set up, [`ConfigShield::new`] fails and the
//! program is never started unprotected. Only Linux has a sandbox today; elsewhere the error says
//! so.

use craft_anything_evidence::{ErrorCode, ToolError};
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

/// Most entries the scan of a config folder visits before it refuses (a config folder is small).
const SCAN_LIMIT: usize = 4096;
/// Deepest folder the scan enters.
const SCAN_DEPTH: usize = 8;

/// A read-only view of the config folders, applied to a child process.
#[derive(Debug, Clone)]
pub struct ConfigShield {
    bwrap: PathBuf,
    /// Canonical config folders.
    roots: Vec<PathBuf>,
    /// Everything mounted read-only: the roots, their other mounts, and the targets of links that
    /// leave them (with their other mounts).
    read_only: Vec<PathBuf>,
    /// Folders above `read_only`, bound onto themselves (outermost first) so they cannot be renamed.
    pins: Vec<PathBuf>,
    /// `investigations/` of every root: writable.
    evidence: Vec<PathBuf>,
    /// Canonical folders that stay writable, even when they sit inside a protected one.
    writable: Vec<PathBuf>,
    /// Service sockets and folders hidden from the child; `true` for a folder.
    masked: Vec<(PathBuf, bool)>,
}

impl ConfigShield {
    /// Shield `config_dirs` (every folder the app may read its settings from) using the system
    /// `bwrap`. Fails when the sandbox is unavailable, so the caller can refuse to run.
    pub fn new(config_dirs: &[PathBuf]) -> Result<Self, ToolError> {
        let bwrap = system_bwrap()?;
        let shield = Self::build(config_dirs, bwrap)?;
        shield.trial()?;
        Ok(shield)
    }

    /// Like [`ConfigShield::new`] with a chosen `bwrap` (tests use an absent one to prove that the
    /// refusal holds).
    pub fn with_bwrap(config_dirs: &[PathBuf], bwrap: &Path) -> Result<Self, ToolError> {
        probe(bwrap)?;
        let shield = Self::build(config_dirs, bwrap.to_owned())?;
        shield.trial()?;
        Ok(shield)
    }

    fn build(config_dirs: &[PathBuf], bwrap: PathBuf) -> Result<Self, ToolError> {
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

        let mut read_only = roots.clone();
        let mut budget = SCAN_LIMIT;
        for root in &roots {
            scan(root, root, &roots, home.as_deref(), &mut read_only, &mut budget, 0)?;
        }
        // Other mounts of the same files, for the roots and for the link targets alike.
        let mounts = mount_table()?;
        let known = read_only.clone();
        for path in &known {
            for alias in aliases(&mounts, path) {
                if alias.exists() && !read_only.contains(&alias) {
                    read_only.push(alias);
                }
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
        let masked = masks(std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).as_deref());
        Ok(ConfigShield { bwrap, roots, read_only, pins, evidence, writable: Vec::new(), masked })
    }

    /// Keep `path` writable (the project the builder works on). Refused when it is, or holds, a
    /// protected path: that would hand the config back.
    pub fn writable(mut self, path: &Path) -> Result<Self, ToolError> {
        let real = std::fs::canonicalize(path).map_err(|e| ToolError::io(format!("resolve {}", path.display()), e))?;
        if let Some(cfg) = self.read_only.iter().find(|p| p.starts_with(&real)) {
            return Err(bad(
                format!("The writable folder {} is, or holds, the protected path {}.", real.display(), cfg.display()),
                "Keep projects outside the config folder.",
            ));
        }
        if !self.writable.contains(&real) {
            self.writable.push(real);
        }
        Ok(self)
    }

    /// The program and leading arguments that start `program` under the shield. The caller's own
    /// arguments follow.
    pub(crate) fn wrap(&self, program: &OsString, lead: &[OsString]) -> (OsString, Vec<OsString>) {
        let mut args: Vec<OsString> = vec!["--dev-bind".into(), "/".into(), "/".into()];
        for p in &self.pins {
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
        for (path, is_dir) in &self.masked {
            if *is_dir {
                args.extend(["--tmpfs".into(), path.into()]);
            } else {
                args.extend(["--ro-bind".into(), "/dev/null".into(), path.into()]);
            }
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
    /// that is busy, a path the kernel refuses) is found now and not when the builder runs.
    fn trial(&self) -> Result<(), ToolError> {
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

/// Walks a config folder (never into a link) and collects what links in it point at outside the
/// roots. Refuses what cannot be protected: a hard-linked file, a link that dangles or goes through
/// other links, a link to a folder that holds the home folder.
fn scan(dir: &Path, root: &Path, roots: &[PathBuf], home: Option<&Path>, out: &mut Vec<PathBuf>, budget: &mut usize, depth: usize) -> Result<(), ToolError> {
    if depth > SCAN_DEPTH {
        return Err(bad(format!("{} is nested too deeply to check.", dir.display()), "Flatten the config folder."));
    }
    let entries = std::fs::read_dir(dir).map_err(|e| ToolError::io(format!("read {}", dir.display()), e))?;
    for entry in entries {
        let entry = entry.map_err(|e| ToolError::io(format!("read {}", dir.display()), e))?;
        *budget = budget.checked_sub(1).ok_or_else(|| bad(format!("{} holds too many entries to check.", root.display()), "Clean up the config folder."))?;
        let path = entry.path();
        let kind = entry.file_type().map_err(|e| ToolError::io(format!("inspect {}", path.display()), e))?;
        if kind.is_symlink() {
            if let Some(target) = resolve_link(&path, roots, home)?
                && !out.contains(&target)
            {
                out.push(target);
            }
        } else if kind.is_dir() {
            // The evidence folder is the writable exception; it is not config.
            if depth == 0 && path == root.join("investigations") {
                continue;
            }
            scan(&path, root, roots, home, out, budget, depth + 1)?;
        } else if kind.is_file() {
            let meta = entry.metadata().map_err(|e| ToolError::io(format!("inspect {}", path.display()), e))?;
            refuse_hard_link(&path, &meta)?;
        }
    }
    Ok(())
}

/// Where a link inside a config folder really leads, when that is outside every root.
fn resolve_link(link: &Path, roots: &[PathBuf], home: Option<&Path>) -> Result<Option<PathBuf>, ToolError> {
    let canonical = std::fs::canonicalize(link)
        .map_err(|_| bad(format!("The link {} does not lead to an existing file, so it cannot be protected.", link.display()), "Remove or repair the link."))?;
    if roots.iter().any(|r| canonical.starts_with(r)) {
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
    if canonical.parent().is_none() || home.is_some_and(|h| h.starts_with(&canonical)) {
        return Err(bad(
            format!("The link {} leads to {}, which holds the home folder, so it cannot be mounted read-only.", link.display(), canonical.display()),
            "Point the link at a file or folder of its own.",
        ));
    }
    let meta = std::fs::metadata(&canonical).map_err(|e| ToolError::io(format!("inspect {}", canonical.display()), e))?;
    refuse_hard_link(&canonical, &meta)?;
    Ok(Some(canonical))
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

/// Unescapes the octal sequences (`\040`) the kernel writes in mount paths.
fn unescape(field: &str) -> PathBuf {
    let bytes = field.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let octal = (bytes[i] == b'\\' && i + 4 <= bytes.len())
            .then(|| std::str::from_utf8(&bytes[i + 1..i + 4]).ok().and_then(|d| u8::from_str_radix(d, 8).ok()))
            .flatten();
        match octal {
            Some(b) => {
                out.push(b);
                i += 4;
            }
            None => {
                out.push(bytes[i]);
                i += 1;
            }
        }
    }
    PathBuf::from(String::from_utf8_lossy(&out).into_owned())
}

fn parse_mounts(table: &str) -> Vec<Mount> {
    table
        .lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split_whitespace().collect();
            (f.len() > 5).then(|| Mount { dev: f[2].to_owned(), root: unescape(f[3]), point: unescape(f[4]) })
        })
        .collect()
}

/// Other paths at which the same files of `path` are visible (a bind mount, a second mount of the
/// same disk).
fn aliases(mounts: &[Mount], path: &Path) -> Vec<PathBuf> {
    // The mount that serves `path`: the most specific one, the latest when two share a point.
    let Some(host) = mounts.iter().filter(|m| path.starts_with(&m.point)).max_by_key(|m| m.point.components().count()) else {
        return Vec::new();
    };
    let Ok(rel) = path.strip_prefix(&host.point) else { return Vec::new() };
    let on_disk = host.root.join(rel);
    let mut found: Vec<PathBuf> = Vec::new();
    for m in mounts.iter().filter(|m| m.dev == host.dev) {
        let Ok(inside) = on_disk.strip_prefix(&m.root) else { continue };
        let alias = m.point.join(inside);
        if alias != path && !found.contains(&alias) {
            found.push(alias);
        }
    }
    found
}

fn mount_table() -> Result<Vec<Mount>, ToolError> {
    if !cfg!(target_os = "linux") {
        return Ok(Vec::new());
    }
    let table = std::fs::read_to_string("/proc/self/mountinfo")
        .map_err(|_| unavailable("the list of mounts cannot be read, so other mounts of the config folder cannot be found."))?;
    Ok(parse_mounts(&table))
}

/// Sockets and folders of services that start processes outside the sandbox, as they exist now.
fn masks(runtime: Option<&Path>) -> Vec<(PathBuf, bool)> {
    let mut candidates: Vec<PathBuf> =
        ["/run/docker.sock", "/run/podman", "/run/containerd", "/run/dbus/system_bus_socket"].iter().map(PathBuf::from).collect();
    if let Some(rt) = runtime {
        candidates.extend(["bus", "systemd", "dbus-1", "podman", "docker.sock"].iter().map(|n| rt.join(n)));
    }
    let mut out: Vec<(PathBuf, bool)> = Vec::new();
    for c in candidates {
        let Ok(real) = std::fs::canonicalize(&c) else { continue };
        let is_dir = real.is_dir();
        if !out.iter().any(|(p, _)| *p == real) {
            out.push((real, is_dir));
        }
    }
    out
}

fn unavailable(why: &str) -> ToolError {
    ToolError::unavailable(format!("Deep mode cannot start programs for the builder: {why}"))
        .with_remediation("Install bubblewrap (bwrap) and make sure unprivileged user namespaces are allowed, or turn Deep mode off.")
}

fn system_bwrap() -> Result<PathBuf, ToolError> {
    static FOUND: std::sync::OnceLock<Result<PathBuf, String>> = std::sync::OnceLock::new();
    FOUND
        .get_or_init(|| {
            if !cfg!(target_os = "linux") {
                return Err(format!("{} has no sandbox for them yet.", std::env::consts::OS));
            }
            let path = crate::which::which("bwrap").ok_or_else(|| "the sandbox program bwrap is not installed.".to_owned())?;
            probe(&path).map(|()| path).map_err(|e| e.message)
        })
        .clone()
        .map_err(|why| unavailable(&why))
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

    fn shield(dirs: &[&Path]) -> ConfigShield {
        // The argument list does not need a working bwrap, only the folders.
        let dirs: Vec<PathBuf> = dirs.iter().map(|d| d.to_path_buf()).collect();
        ConfigShield::build(&dirs, PathBuf::from("bwrap")).expect("shield")
    }

    fn refused(dirs: &[&Path]) -> ToolError {
        let dirs: Vec<PathBuf> = dirs.iter().map(|d| d.to_path_buf()).collect();
        ConfigShield::build(&dirs, PathBuf::from("bwrap")).expect_err("refused")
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
        let project = config.join("project");
        std::fs::create_dir_all(&project).expect("project");
        let s = shield(&[&config]);
        // A project inside the config folder is allowed: the config files are not in it.
        assert!(s.clone().writable(&project).is_ok());
        // The folder that holds the config is not.
        let err = s.writable(&base).expect_err("refused");
        assert_eq!(err.code, ErrorCode::BadSettings);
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
        assert!(ConfigShield::build(std::slice::from_ref(&config), PathBuf::from("bwrap")).is_ok());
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
        let mounts = parse_mounts(table);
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

    #[test]
    fn service_sockets_that_start_processes_are_hidden_when_present() {
        let (_keep, base) = base();
        std::fs::create_dir_all(base.join("systemd")).expect("systemd");
        std::fs::write(base.join("bus"), "").expect("bus");
        let masked = masks(Some(&base));
        assert!(masked.contains(&(base.join("bus"), false)), "{masked:?}");
        assert!(masked.contains(&(base.join("systemd"), true)), "{masked:?}");
        assert!(!masked.iter().any(|(p, _)| p == &base.join("podman")), "absent paths are skipped: {masked:?}");
    }
}

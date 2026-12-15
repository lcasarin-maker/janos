//! Keeps a child process away from the operator's config folder.
//!
//! The tool-level guard only sees what goes through `Engine::call`. A builder in Deep mode also
//! runs programs of its own (a build command, an agent CLI, a check, a screenshot helper), and
//! those could write `config.toml` or `config.pending.toml` directly and make the app run a
//! command the next time it loads its settings. A [`ConfigShield`] closes that route: the child is
//! started through `bwrap` with the config folder mounted read-only, so the write fails with
//! `EROFS` whatever path or link the program uses to reach it.
//!
//! Only `investigations/` stays writable (the MCP child saves its evidence there), plus the paths
//! the caller names with [`ConfigShield::writable`] (the project the builder is working on).
//!
//! There is no fallback: when the sandbox cannot be set up, [`ConfigShield::new`] fails and the
//! program is never started unprotected. Only Linux has a sandbox today; elsewhere the error says
//! so.
//!
//! Known limits: the shield stops file writes, not sockets (a program that can reach a service
//! able to start processes outside the sandbox, such as the user's session bus, can still go
//! around it), and a second mount of the same disk at another path is not an alias it can see.

use craft_anything_evidence::{ErrorCode, ToolError};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// A read-only view of the config folders, applied to a child process.
#[derive(Debug, Clone)]
pub struct ConfigShield {
    bwrap: PathBuf,
    /// Canonical config folders, mounted read-only.
    protected: Vec<PathBuf>,
    /// Targets of links that sit directly in a config folder and point at files elsewhere.
    linked_files: Vec<PathBuf>,
    /// Canonical folders that stay writable, even when they sit inside a protected one.
    writable: Vec<PathBuf>,
}

impl ConfigShield {
    /// Shield `config_dirs` (every folder the app may read its settings from) using the system
    /// `bwrap`. Fails when the sandbox is unavailable, so the caller can refuse to run.
    pub fn new(config_dirs: &[PathBuf]) -> Result<Self, ToolError> {
        let bwrap = system_bwrap()?;
        Self::build(config_dirs, bwrap)
    }

    /// Like [`ConfigShield::new`] with a chosen `bwrap` (tests use an absent one to prove that the
    /// refusal holds).
    pub fn with_bwrap(config_dirs: &[PathBuf], bwrap: &Path) -> Result<Self, ToolError> {
        probe(bwrap)?;
        Self::build(config_dirs, bwrap.to_owned())
    }

    fn build(config_dirs: &[PathBuf], bwrap: PathBuf) -> Result<Self, ToolError> {
        let home = std::env::var_os(crate::which::HOME_VAR).and_then(|h| std::fs::canonicalize(h).ok());
        let mut protected: Vec<PathBuf> = Vec::new();
        for dir in config_dirs {
            std::fs::create_dir_all(dir).map_err(|e| ToolError::io(format!("create {}", dir.display()), e))?;
            let real = std::fs::canonicalize(dir).map_err(|e| ToolError::io(format!("resolve {}", dir.display()), e))?;
            if real.parent().is_none() || home.as_ref().is_some_and(|h| h.starts_with(&real)) {
                return Err(ToolError::new(
                    ErrorCode::BadSettings,
                    format!("The config folder {} is the root or holds the home folder, so it cannot be mounted read-only.", real.display()),
                )
                .with_remediation("Point CRAFT_ANYTHING_CONFIG_DIR at a folder of its own."));
            }
            // A mount needs something to mount over: the evidence folder exists before the child
            // starts, or the child could create it (and anything else beside it) itself.
            let evidence = real.join("investigations");
            std::fs::create_dir_all(&evidence).map_err(|e| ToolError::io(format!("create {}", evidence.display()), e))?;
            if !protected.contains(&real) {
                protected.push(real);
            }
        }
        // A folder inside another protected one is already covered by it.
        let all = protected.clone();
        protected.retain(|p| !all.iter().any(|q| q != p && p.starts_with(q)));
        let linked_files = protected.iter().flat_map(|p| links_to_files(p)).collect();
        Ok(ConfigShield { bwrap, protected, linked_files, writable: Vec::new() })
    }

    /// Keep `path` writable (the project the builder works on). Refused when it is, or holds, a
    /// protected folder: that would hand the config back.
    pub fn writable(mut self, path: &Path) -> Result<Self, ToolError> {
        let real = std::fs::canonicalize(path).map_err(|e| ToolError::io(format!("resolve {}", path.display()), e))?;
        if let Some(cfg) = self.protected.iter().find(|p| p.starts_with(&real)) {
            return Err(ToolError::new(
                ErrorCode::BadSettings,
                format!("The writable folder {} is, or holds, the config folder {}.", real.display(), cfg.display()),
            )
            .with_remediation("Keep projects outside the config folder."));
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
        for p in self.protected.iter().chain(&self.linked_files) {
            args.extend(["--ro-bind".into(), p.into(), p.into()]);
        }
        // Mounted after the read-only layer, so they win; the shield refused any that holds a
        // protected folder.
        let evidence = self.protected.iter().map(|p| p.join("investigations"));
        for w in evidence.chain(self.writable.iter().cloned()) {
            args.extend(["--bind".into(), (&w).into(), (&w).into()]);
        }
        // The child stays in the caller's process group, so a timeout still kills it.
        args.push("--die-with-parent".into());
        args.push("--".into());
        args.push(program.clone());
        args.extend(lead.iter().cloned());
        (self.bwrap.clone().into_os_string(), args)
    }

    /// The folders mounted read-only, for messages and tests.
    pub fn protected(&self) -> &[PathBuf] {
        &self.protected
    }
}

/// Files outside a config folder that a link directly inside it points at (a dotfile manager
/// links `config.toml` to its own store). A write through such a link would reach the file, not
/// the folder, so the file is mounted read-only too.
fn links_to_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_symlink()))
        .filter_map(|e| std::fs::canonicalize(e.path()).ok())
        .filter(|target| target.is_file() && !target.starts_with(dir))
        .collect()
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

/// Runs a trivial program under `bwrap` with the same mounts the shield uses.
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
    fn protected_folder_is_read_only_and_evidence_is_not() {
        let dir = tempfile::tempdir().expect("dir");
        let s = shield(&[dir.path()]);
        let (program, args) = s.wrap(&"sh".into(), &["-c".into()]);
        assert_eq!(program, OsString::from("bwrap"));
        let real = std::fs::canonicalize(dir.path()).expect("real");
        let args: Vec<String> = args.iter().map(|a| a.to_string_lossy().into_owned()).collect();
        let at = |flag: &str, path: &Path| args.windows(3).position(|w| w[0] == flag && w[1] == path.to_string_lossy() && w[2] == path.to_string_lossy());
        let ro = at("--ro-bind", &real).expect("config mounted read-only");
        let rw = at("--bind", &real.join("investigations")).expect("evidence stays writable");
        assert!(ro < rw, "the writable mount must come after the read-only one");
        assert!(args.ends_with(&["--".into(), "sh".into(), "-c".into()]), "{args:?}");
    }

    #[test]
    fn writable_folder_cannot_hold_the_config() {
        let dir = tempfile::tempdir().expect("dir");
        let config = dir.path().join("cfg");
        let project = config.join("project");
        std::fs::create_dir_all(&project).expect("project");
        let s = shield(&[&config]);
        // A project inside the config folder is allowed: the config files are not in it.
        assert!(s.clone().writable(&project).is_ok());
        // The folder that holds the config is not.
        let err = s.writable(dir.path()).expect_err("refused");
        assert_eq!(err.code, ErrorCode::BadSettings);
    }

    #[test]
    fn home_folder_is_never_mounted_read_only() {
        let Some(home) = std::env::var_os(crate::which::HOME_VAR).map(PathBuf::from).filter(|h| h.is_dir()) else { return };
        let err = ConfigShield::build(&[home], PathBuf::from("bwrap")).expect_err("refused");
        assert_eq!(err.code, ErrorCode::BadSettings);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_a_file_elsewhere_is_covered_too() {
        let dir = tempfile::tempdir().expect("dir");
        let config = dir.path().join("cfg");
        std::fs::create_dir_all(&config).expect("cfg");
        let store = dir.path().join("store.toml");
        std::fs::write(&store, "x = 1").expect("store");
        std::os::unix::fs::symlink(&store, config.join("config.toml")).expect("link");
        let s = shield(&[&config]);
        let real_store = std::fs::canonicalize(&store).expect("real");
        assert!(s.linked_files.contains(&real_store), "{:?}", s.linked_files);
    }

    #[test]
    fn nested_config_folders_collapse_into_the_outer_one() {
        let dir = tempfile::tempdir().expect("dir");
        let inner = dir.path().join("inner");
        std::fs::create_dir_all(&inner).expect("inner");
        let s = shield(&[dir.path(), &inner]);
        assert_eq!(s.protected().len(), 1);
    }
}

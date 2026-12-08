//! Keeps agents out of the operator's configuration folder. `config.toml` names programs that are
//! started (plugins, extra MCP servers, engine paths), so an agent that can write there can run
//! its own command. [`crate::Engine::call`] asks here before any tool runs for an agent.

use crate::session::Session;
use crate::tool::{Caller, Effects, ToolSpec};
use craft_anything_evidence::ToolError;
use serde_json::{Value, json};
use std::path::{Component, Path, PathBuf};

/// Tools whose whole job is to change which programs the configuration names.
const OPERATOR_ONLY: [&str; 2] = ["plugins_add", "plugins_remove"];

/// The settings an agent may change: none of them names a program, a folder or an approval.
const AGENT_SETTINGS: [&str; 5] = ["mode", "theme", "ui_scale", "language", "build"];

/// Params that name a folder a tool may write several files into.
const FOLDER_PARAMS: [&str; 7] = ["output", "output_dir", "output_directory", "folder", "directory", "project_folder", "projects_dir"];

/// Params that hold a file's contents, never a destination (`//` is a comment, not the root).
const TEXT_PARAMS: [&str; 4] = ["content", "text", "old_text", "new_text"];

const MAX_LINKS: u32 = 40;
const MAX_FOLDER_ENTRIES: usize = 100_000;

pub(crate) fn check(spec: &ToolSpec, params: &Value, session: &Session, caller: Caller) -> Result<(), ToolError> {
    if !matches!(caller, Caller::Mcp | Caller::Agent) {
        return Ok(());
    }
    if OPERATOR_ONLY.contains(&spec.id) || (spec.id == "settings_set" && !agent_may_set(params)) {
        return Err(refusal(spec.id, "changes which programs Craft Anything runs, so only you can do it."));
    }
    let guard = Guard::new(session);
    guard.walk(spec, None, params)
}

/// `auto_mode` is allowed only to turn it off, which makes a build ask more.
fn agent_may_set(params: &Value) -> bool {
    let key = params.get("key").and_then(Value::as_str).unwrap_or_default();
    let first = key.split('.').next().unwrap_or_default().trim();
    AGENT_SETTINGS.contains(&first) || (key == "auto_mode" && params.get("value") == Some(&Value::Bool(false)))
}

fn refusal(tool: &str, why: &str) -> ToolError {
    ToolError::invalid(format!("{tool} {why}"))
        .with_remediation("Pick a folder outside Craft Anything's settings folder, or make the change yourself in Settings.")
        .with_details(json!({"reason": "operator_config", "tool": tool}))
}

struct Guard {
    config: Vec<PathBuf>,
    /// The agent's own work areas below the configuration folder: unsaved investigations, and
    /// the open project when it sits there.
    work: Vec<PathBuf>,
    bases: Vec<PathBuf>,
}

impl Guard {
    fn new(session: &Session) -> Guard {
        let cwd = std::env::current_dir().unwrap_or_default();
        let config: Vec<PathBuf> = [session.config_dir(), crate::settings::config_dir()].iter().map(|d| real(&cwd.join(d))).collect();
        let mut work: Vec<PathBuf> = config.iter().map(|d| d.join("investigations")).collect();
        let mut bases = vec![cwd];
        if let Some(project) = &session.project {
            let root = real(&std::path::absolute(&project.root).unwrap_or_else(|_| project.root.clone()));
            if !config.iter().any(|dir| starts_with(dir, &root)) {
                work.push(root);
            }
            bases.push(project.root.clone());
            bases.push(project.root.join("app"));
        }
        Guard { config, work, bases }
    }

    fn walk(&self, spec: &ToolSpec, key: Option<&str>, value: &Value) -> Result<(), ToolError> {
        match value {
            Value::String(text) => self.text(spec, key, text),
            Value::Array(items) => items.iter().try_for_each(|v| self.walk(spec, key, v)),
            Value::Object(map) => map.iter().try_for_each(|(k, v)| self.walk(spec, Some(k), v)),
            _ => Ok(()),
        }
    }

    fn text(&self, spec: &ToolSpec, key: Option<&str>, text: &str) -> Result<(), ToolError> {
        // Longer than any path, or several lines: prose, not a destination.
        if key.is_some_and(|k| TEXT_PARAMS.contains(&k)) || text.trim().is_empty() || text.len() > 4096 || text.contains(['\n', '\0']) {
            return Ok(());
        }
        let writes = spec.effects.contains(Effects::WRITES_FILESYSTEM);
        // A folder above the configuration can receive `craft-anything/config.toml` from an
        // archive. A path on a connected device is not one on this computer.
        let may_hold = writes && key != Some("device_path") && (text.contains(['/', '\\']) || text.trim() == "..");
        for path in self.readings(text) {
            if self.inside(&path) || may_hold && self.holds(&path) || self.same_file(&path) {
                return Err(refusal(spec.id, "can't use a path in or around Craft Anything's settings folder."));
            }
            if writes && key.is_some_and(|k| FOLDER_PARAMS.contains(&k)) && path.is_dir() {
                self.links_below(spec, &path)?;
            }
        }
        Ok(())
    }

    /// Everywhere `text` could lead if a tool took it as a path.
    fn readings(&self, text: &str) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for text in [text, text.trim()] {
            let text = text.strip_prefix("file://").unwrap_or(text);
            let path = match (text.strip_prefix("~/"), dirs::home_dir()) {
                (Some(rest), Some(home)) => home.join(rest),
                _ => PathBuf::from(text),
            };
            for base in &self.bases {
                let joined = base.join(&path);
                // As the system opens it, and as a tool that tidies `..` away first would.
                for reading in [real(&joined), real(&crate::workspace::normalized(&joined))] {
                    if !out.contains(&reading) {
                        out.push(reading);
                    }
                }
            }
        }
        out
    }

    /// In the configuration folder, outside the work areas.
    fn inside(&self, path: &Path) -> bool {
        self.config.iter().any(|dir| starts_with(path, dir)) && !self.work.iter().any(|dir| starts_with(path, dir))
    }

    /// A folder that contains the configuration folder.
    fn holds(&self, path: &Path) -> bool {
        self.config.iter().any(|dir| starts_with(dir, path))
    }

    /// A hard link to one of the configuration's own files.
    #[cfg(unix)]
    fn same_file(&self, path: &Path) -> bool {
        use std::os::unix::fs::MetadataExt;
        let Ok(found) = std::fs::metadata(path) else { return false };
        if !found.is_file() || found.nlink() < 2 {
            return false;
        }
        self.config
            .iter()
            .filter_map(|dir| std::fs::read_dir(dir).ok())
            .flatten()
            .flatten()
            .filter_map(|e| e.metadata().ok())
            .any(|m| m.dev() == found.dev() && m.ino() == found.ino())
    }

    #[cfg(not(unix))]
    fn same_file(&self, _path: &Path) -> bool {
        false
    }

    /// A link already waiting in an output folder would carry a file written there elsewhere.
    fn links_below(&self, spec: &ToolSpec, folder: &Path) -> Result<(), ToolError> {
        let mut todo = vec![folder.to_path_buf()];
        let mut seen = 0usize;
        while let Some(dir) = todo.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for entry in entries.flatten() {
                seen += 1;
                if seen > MAX_FOLDER_ENTRIES {
                    return Err(refusal(spec.id, "can't check a folder that big for links; pick a new one."));
                }
                let path = entry.path();
                match entry.file_type() {
                    Ok(t) if t.is_dir() => todo.push(path),
                    Ok(t) if t.is_symlink() => {
                        let to = real(&path);
                        if self.inside(&to) || self.holds(&to) {
                            return Err(refusal(spec.id, "can't write into a folder with a link into Craft Anything's settings folder."));
                        }
                    }
                    _ if self.same_file(&path) => {
                        return Err(refusal(spec.id, "can't write into a folder with a link to one of Craft Anything's settings files."));
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
}

/// `Path::starts_with`, ignoring case where the file system usually does.
fn starts_with(path: &Path, base: &Path) -> bool {
    if cfg!(any(windows, target_os = "macos")) {
        let lower = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
        lower(path).starts_with(lower(base))
    } else {
        path.starts_with(base)
    }
}

/// Where an absolute `path` really leads: every link followed, even one whose target doesn't
/// exist yet (a write creates it), and each `..` taken after the links before it.
fn real(path: &Path) -> PathBuf {
    let parts = |p: &Path| p.components().rev().map(|c| PathBuf::from(c.as_os_str())).collect::<Vec<_>>();
    let mut todo = parts(path);
    let mut out = PathBuf::new();
    let mut links = 0;
    while let Some(part) = todo.pop() {
        match part.components().next() {
            Some(Component::Normal(name)) => {
                let next = out.join(name);
                match std::fs::read_link(&next) {
                    Ok(to) if links < MAX_LINKS => {
                        links += 1;
                        if to.is_absolute() {
                            out = PathBuf::new();
                        }
                        todo.extend(parts(&to));
                    }
                    _ => out = next,
                }
            }
            Some(Component::ParentDir) => {
                out.pop();
            }
            Some(Component::CurDir) | None => {}
            Some(root) => out.push(root.as_os_str()),
        }
    }
    // The system's own spelling of what exists (letter case, short names on Windows).
    for existing in out.ancestors() {
        if let (Ok(true_name), Ok(rest)) = (existing.canonicalize(), out.strip_prefix(existing)) {
            // Joining an empty rest would add a trailing `/`, which no file opens with.
            return if rest.as_os_str().is_empty() { true_name } else { true_name.join(rest) };
        }
    }
    out
}

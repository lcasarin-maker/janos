//! Per-run usage record (`run-usage.json` in a project folder) so the latest run's total
//! survives restarts and is exposed to CLI, MCP, and UI surfaces.

use std::path::Path;

use craft_anything_evidence::ToolError;
use craft_anything_platform::fs::{read_file_capped, write_atomic};
use serde::{Deserialize, Serialize};

/// Where [`RunUsage`] is kept in the project folder.
pub const RUN_USAGE_FILE: &str = "run-usage.json";

/// Current `run-usage.json` format version.
pub const RUN_USAGE_VERSION: u32 = 1;

const MAX_RUN_USAGE_BYTES: u64 = 64 * 1024;

/// Token and cost total for a single build run across its finished agent turns.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RunUsage {
    pub version: u32,
    pub turns: u32,
    pub input_tokens: u64,
    pub output_tokens: u64,
    /// At least one turn did not report tokens; counts are a lower bound.
    pub tokens_incomplete: bool,
    /// Total cost in US dollars when every turn reported a valid cost; `None` when unknown.
    pub cost_usd: Option<f64>,
    /// Portion of `cost_usd` charged to an API key (the rest is an agent estimate).
    pub api_billed_usd: f64,
    /// True when `cost_usd` includes any agent estimate rather than only API-key charges.
    pub cost_is_estimate: bool,
    /// True when at least one turn did not report a valid cost, making the run total unknown.
    pub cost_unknown: bool,
}

impl RunUsage {
    /// Record one finished agent turn into this run's total.
    pub fn add_turn(&mut self, input: u64, output: u64, tokens_unknown: bool, cost_usd: Option<f64>, estimate: bool) {
        self.version = RUN_USAGE_VERSION;
        self.turns = self.turns.saturating_add(1);
        self.input_tokens = self.input_tokens.saturating_add(input);
        self.output_tokens = self.output_tokens.saturating_add(output);
        self.tokens_incomplete |= tokens_unknown;
        match cost_usd.filter(|c| c.is_finite() && *c >= 0.0) {
            Some(c) if !self.cost_unknown => {
                *self.cost_usd.get_or_insert(0.0) += c;
                if !estimate {
                    self.api_billed_usd += c;
                }
                self.cost_is_estimate |= estimate;
            }
            Some(_) => {
                self.cost_usd = None;
            }
            None => {
                self.cost_unknown = true;
                self.cost_usd = None;
                self.api_billed_usd = 0.0;
                self.cost_is_estimate = false;
            }
        }
    }

    /// Read the saved run usage for `root`, returning `None` when absent, unreadable, or empty.
    pub fn read(root: &Path) -> Option<RunUsage> {
        let bytes = read_file_capped(&root.join(RUN_USAGE_FILE), MAX_RUN_USAGE_BYTES).ok()?;
        let mut usage: RunUsage = serde_json::from_slice(&bytes).ok()?;
        if usage.turns == 0 {
            return None;
        }
        if usage.cost_unknown {
            usage.cost_usd = None;
        } else if usage.cost_usd.is_some_and(|c| !c.is_finite() || c < 0.0) {
            usage.cost_unknown = true;
            usage.cost_usd = None;
        }
        Some(usage)
    }

    /// Persist this run's usage atomically into `root`.
    pub fn save(&self, root: &Path) -> Result<(), ToolError> {
        let json = serde_json::to_vec_pretty(self).map_err(|e| ToolError::internal(e.to_string()))?;
        write_atomic(&root.join(RUN_USAGE_FILE), &json)
    }

    /// Remove any previous run's usage file when a new run starts.
    pub fn clear(root: &Path) -> Result<(), ToolError> {
        let path = root.join(RUN_USAGE_FILE);
        match std::fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(ToolError::io(path.display(), e)),
        }
    }
}

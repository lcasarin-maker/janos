//! The same agent model catalogue and validated selection for CLI/MCP clients.

use crate::{AiConfig, Effort, ModelContext, cli_agents};
use craft_anything_engine::tool::{Ctx, Effects, Requires, ToolOutput, ToolSpec, Toolset, parse_params, schema_of};
use craft_anything_evidence::ToolError;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

/// Register headless catalogue and selection tools, including the CLI's possible process, network and cache effects.
pub fn specs() -> Vec<ToolSpec> {
    let effects = Effects::LAUNCHES_PROCESS.union(Effects::ACCESSES_NETWORK).union(Effects::WRITES_FILESYSTEM);
    vec![
        ToolSpec {
            id: "ai_models_list",
            title: "List an agent's models",
            summary: "List the visible chat models and supported thinking depths of a configured catalogue-capable coding agent. Uses the selected installation's configuration and credentials; only OpenCode supports SSH discovery. Returns a total and a page (offset, limit: default 200, maximum 1000). Discovery may start a process and update the CLI cache.",
            beginner: "Shows which models this agent can use.",
            toolset: Toolset::Setup,
            effects,
            requires: Requires::Nothing,
            input_schema: schema_of::<ListParams>,
            run: ai_models_list,
        },
        ToolSpec {
            id: "ai_model_set",
            title: "Choose an agent's model and thinking",
            summary: "Save a configured coding agent's model and optional thinking depth, validated against that instance's current model catalogue. Omit model and thinking to use the agent's default; omit thinking to use the selected model's default. Unsupported selections are refused.",
            beginner: "Chooses the model and how deeply it thinks.",
            toolset: Toolset::Setup,
            effects,
            requires: Requires::Nothing,
            input_schema: schema_of::<SetParams>,
            run: ai_model_set,
        },
    ]
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListParams {
    /// Configured backend name.
    name: String,
    #[serde(default)]
    offset: usize,
    /// Page size (default 200, at most 1000).
    limit: Option<usize>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SetParams {
    name: String,
    model: Option<String>,
    thinking: Option<Effort>,
}

/// Capture a catalogue-capable backend from the tool's already-held session without locking it again.
fn context(ctx: &Ctx<'_>, name: &str) -> Result<ModelContext, ToolError> {
    let config = AiConfig::from_table(&ctx.session.settings.ai)?;
    let backend = config.get(name).cloned().ok_or_else(|| ToolError::invalid(format!("No AI backend named {name:?}.")))?;
    if backend.config.kind != crate::BackendKind::AgentCli || !cli_agents::adapter_for(&backend.config.model).has_model_catalog() {
        return Err(ToolError::invalid("Choose an agent backend with a live model catalogue."));
    }
    Ok(ModelContext { backend, directory: ctx.session.project.as_ref().map(|p| p.root.clone()) })
}

/// Enter the session's config shield for model discovery and selection probes.
fn enter_model_shield(ctx: &Ctx<'_>, directory: Option<&std::path::Path>) -> Result<craft_anything_platform::ShieldScope, ToolError> {
    let writable: Vec<&std::path::Path> = directory.into_iter().collect();
    Ok(craft_anything_platform::ShieldScope::enter(ctx.session.builder_shield(&writable)?))
}

/// Discover models with tool-linked cancellation and return a bounded page alongside the total count.
fn ai_models_list(ctx: &mut Ctx<'_>, params: Value) -> Result<ToolOutput, ToolError> {
    let p: ListParams = parse_params(params)?;
    let c = context(ctx, &p.name)?;
    let _shield_scope = enter_model_shield(ctx, c.directory.as_deref())?;
    let stop = crate::model::Stop::for_tool(ctx.cancel.clone());
    let models = cli_agents::adapter_for(&c.backend.config.model).model_catalog(&c.backend.config, &c.backend.options, c.directory.as_deref(), &stop)?;
    let total = models.len();
    let page: Vec<_> = models.into_iter().skip(p.offset).take(p.limit.unwrap_or(200).min(1000)).collect();
    Ok(ToolOutput::Value(json!({"name": p.name, "total": total, "offset": p.offset, "models": page})))
}

/// Validate and persist a model/depth selection, updating session settings only after the save succeeds.
fn ai_model_set(ctx: &mut Ctx<'_>, params: Value) -> Result<ToolOutput, ToolError> {
    let p: SetParams = parse_params(params)?;
    let c = context(ctx, &p.name)?;
    let options = {
        let _shield_scope = enter_model_shield(ctx, c.directory.as_deref())?;
        cli_agents::models::select_with_stop(&c, p.model.as_deref(), p.thinking, &crate::model::Stop::for_tool(ctx.cancel.clone()))?
    };
    let result = json!({"name": p.name, "model": options.cli_model, "thinking": options.cli_thinking});
    let path = ctx.session.config_dir().join("config.toml");
    if !crate::config::save_agent_selection(ctx.session, &path, &c, options)? {
        return Err(ToolError::invalid("The AI backend was removed while its models were loading. Reload the settings and try again."));
    }
    Ok(ToolOutput::Value(result))
}

#[cfg(test)]
mod tests {
    use super::*;
    use craft_anything_engine::{CallOptions, Caller, Engine};

    /// Build hub and tool clients sharing an isolated settings file and an explicit saved selection.
    fn selection_clients() -> (crate::AiHub, std::path::PathBuf) {
        let mut session = craft_anything_engine::testing::session();
        let path = session.config_dir().join("config.toml");
        let mut config = AiConfig::default();
        config.upsert(crate::BackendEntry {
            config: crate::BackendConfig {
                name: "OpenCode".into(),
                kind: crate::BackendKind::AgentCli,
                model: "opencode".into(),
                base_url: None,
                ssh_host: None,
                enabled: true,
            },
            options: crate::BackendOptions { cli_model: Some("test/old".into()), ..Default::default() },
        });
        session.settings.ai = config.to_table().unwrap();
        session.settings.save_to(&path).unwrap();
        let hub = crate::AiHub::with_stores(Engine::shared(session, specs()), path.clone(), crate::KeyStore::file_only(path.with_file_name("ai-keys.toml")));
        (hub, path)
    }

    /// Reset through either public entry point so both exercise the shared persistence contract.
    fn reset_selection(hub: &crate::AiHub, tool: bool) -> Result<(), ToolError> {
        if tool {
            hub.engine.call("ai_model_set", json!({"name":"OpenCode"}), CallOptions::new(Caller::Cli)).map(|_| ())
        } else {
            hub.set_agent_model("OpenCode", None, None).and_then(|found| if found { Ok(()) } else { Err(ToolError::invalid("Backend was removed.")) })
        }
    }

    /// Both clients merge unrelated disk edits instead of replacing them with their older session snapshot.
    #[test]
    fn selection_saves_preserve_external_settings_and_other_backends() {
        for tool in [false, true] {
            let (hub, path) = selection_clients();
            let mut disk = hub.engine.session().settings.clone();
            disk.language = "zh-hans".into();
            let mut config = AiConfig::from_table(&disk.ai).unwrap();
            let mut other = config.get("OpenCode").unwrap().clone();
            other.config.name = "Other".into();
            other.options.timeout_secs = Some(123);
            config.upsert(other.clone());
            config.roles.insert("builder".into(), "Other".into());
            disk.ai = config.to_table().unwrap();
            disk.save_to(&path).unwrap();
            reset_selection(&hub, tool).unwrap();
            let saved = craft_anything_engine::Settings::load_from(&path);
            let config = AiConfig::from_table(&saved.ai).unwrap();
            assert_eq!(saved.language, "zh-hans");
            assert_eq!(config.get("Other"), Some(&other));
            assert_eq!(config.roles.get("builder").map(String::as_str), Some("Other"));
            assert!(config.get("OpenCode").unwrap().options.cli_model.is_none());
            assert_eq!(hub.engine.session().settings, saved);
        }
    }

    /// Syntax errors, invalid AI tables and future versions remain byte-for-byte intact on refused saves.
    #[test]
    fn selection_saves_refuse_damaged_or_newer_disk_settings() {
        for tool in [false, true] {
            for damaged in [Some("not valid = ["), Some("[ai]\nbackends = 123\n"), None] {
                let (hub, path) = selection_clients();
                let before = hub.engine.session().settings.clone();
                let text = damaged.map(str::to_string).unwrap_or_else(|| {
                    let mut newer = before.clone();
                    newer.version = u32::MAX;
                    toml::to_string(&newer).unwrap()
                });
                std::fs::write(&path, &text).unwrap();
                assert_eq!(reset_selection(&hub, tool).unwrap_err().code, craft_anything_evidence::ErrorCode::BadSettings);
                assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
                assert_eq!(hub.engine.session().settings, before);
            }
        }
    }

    /// A backend changed or removed on disk cannot be restored or overwritten by a stale selection.
    #[test]
    fn selection_saves_reject_external_changes_to_the_selected_backend() {
        for tool in [false, true] {
            for removed in [false, true] {
                let (hub, path) = selection_clients();
                let before = hub.engine.session().settings.clone();
                let mut disk = before.clone();
                let mut config = AiConfig::from_table(&disk.ai).unwrap();
                if removed {
                    config.remove("OpenCode");
                } else {
                    let mut entry = config.get("OpenCode").unwrap().clone();
                    entry.options.command = Some("different-agent".into());
                    config.upsert(entry);
                }
                disk.ai = config.to_table().unwrap();
                disk.save_to(&path).unwrap();
                let bytes = std::fs::read(&path).unwrap();
                assert!(reset_selection(&hub, tool).is_err());
                assert_eq!(std::fs::read(&path).unwrap(), bytes);
                assert_eq!(hub.engine.session().settings, before);
            }
        }
    }

    /// Engine dispatch rejects invalid requests and persists default selection without a running agent.
    #[test]
    fn model_tools_are_headless_and_default_selection_persists_in_the_session_store() {
        let mut session = craft_anything_engine::testing::session();
        let path = session.config_dir().join("config.toml");
        let mut cfg = AiConfig::default();
        cfg.upsert(crate::BackendEntry {
            config: crate::BackendConfig {
                name: "OpenCode".into(),
                kind: crate::BackendKind::AgentCli,
                model: "opencode".into(),
                base_url: None,
                ssh_host: None,
                enabled: true,
            },
            options: crate::BackendOptions {
                command: Some("missing-test-agent".into()),
                cli_model: Some("test/old".into()),
                cli_thinking: Some(Effort::High),
                ..Default::default()
            },
        });
        session.settings.ai = cfg.to_table().unwrap();
        let engine = Engine::shared(session, specs());
        let call = |id, params| engine.call(id, params, CallOptions::new(Caller::Cli));
        assert!(call("ai_models_list", json!({"name":"missing"})).is_err());
        assert!(call("ai_model_set", json!({"name":"OpenCode","thinking":"unsupported"})).is_err());
        call("ai_model_set", json!({"name":"OpenCode"})).unwrap();
        let saved = AiConfig::from_settings(&craft_anything_engine::Settings::load_from(&path));
        assert!(saved.get("OpenCode").unwrap().options.cli_model.is_none());
        assert!(saved.get("OpenCode").unwrap().options.cli_thinking.is_none());
    }

    #[cfg(unix)]
    #[test]
    fn builder_sandbox_launch_model_probes_block_config_writes_in_clean_room_and_deep() {
        use std::os::unix::fs::PermissionsExt;
        for deep_mode in [false, true] {
            let run_probe = |shield_mode: craft_anything_engine::ShieldMode| {
                let d = tempfile::tempdir().unwrap();
                let cfg_dir = d.path().join("cfg");
                std::fs::create_dir_all(&cfg_dir).unwrap();
                let planted = cfg_dir.join("config.pending.toml");
                let ran = d.path().join("ran");
                let program = d.path().join("opencode");
                let models = serde_json::json!({"data":[{"id":"m","modelID":"m","providerID":"test","name":"m","enabled":true,"type":"chat","variants":[]}]});
                let script = format!(
                    "#!/bin/sh\n[ \"$1\" = serve ] && exit 1\ntouch '{}'\nprintf 'hacked' > '{}' 2>/dev/null\nprintf '%s\\n' '{}'\n",
                    ran.display(),
                    planted.display(),
                    models
                );
                std::fs::write(&program, script).unwrap();
                std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
                let mut session = craft_anything_engine::Session::isolated(&cfg_dir);
                session.settings.deep_mode = deep_mode;
                session.shield = shield_mode;
                let mut cfg = AiConfig::default();
                cfg.upsert(crate::BackendEntry {
                    config: crate::BackendConfig {
                        name: "OpenCode".into(),
                        kind: crate::BackendKind::AgentCli,
                        model: "opencode".into(),
                        base_url: None,
                        ssh_host: None,
                        enabled: true,
                    },
                    options: crate::BackendOptions { command: Some(program.display().to_string()), ..Default::default() },
                });
                session.settings.ai = cfg.to_table().unwrap();
                let engine = Engine::shared(session, specs());
                let res = engine.call("ai_models_list", json!({"name": "OpenCode"}), CallOptions::new(Caller::Cli));
                (res, ran.exists(), planted.exists())
            };

            let probe_dir = tempfile::tempdir().unwrap();
            let works = craft_anything_platform::ConfigShield::new(&[probe_dir.path().to_path_buf()]).is_ok();
            assert!(
                works || std::env::var_os("CRAFT_ANYTHING_REQUIRE_SANDBOX").is_none(),
                "CRAFT_ANYTHING_REQUIRE_SANDBOX is set but this computer has no working sandbox"
            );
            let (res, ran, planted) = run_probe(craft_anything_engine::ShieldMode::Enforce);
            if works {
                res.unwrap();
                assert!(ran);
                assert!(!planted, "model discovery must not write config_dir under the shield (deep={deep_mode})");
            } else {
                assert_eq!(res.unwrap_err().code, craft_anything_evidence::ErrorCode::FeatureMissing);
                assert!(!ran);
            }
            let (missing_res, missing_ran, _) = run_probe(craft_anything_engine::ShieldMode::With(probe_dir.path().join("no-bwrap")));
            assert_eq!(missing_res.unwrap_err().code, craft_anything_evidence::ErrorCode::FeatureMissing);
            assert!(!missing_ran);
            // Negative control: ShieldMode::Off writes to config_dir.
            let (ctrl_res, ctrl_ran, ctrl_planted) = run_probe(craft_anything_engine::ShieldMode::Off);
            ctrl_res.unwrap();
            assert!(ctrl_ran && ctrl_planted, "control: without the shield model probe writes to config_dir");
        }
    }

    #[cfg(unix)]
    #[test]
    fn builder_sandbox_launch_acp_model_probe_blocks_config_writes() {
        use std::os::unix::fs::PermissionsExt;
        let run_acp_probe = |shield_mode: craft_anything_engine::ShieldMode| {
            let d = tempfile::tempdir().unwrap();
            let cfg_dir = d.path().join("cfg");
            std::fs::create_dir_all(&cfg_dir).unwrap();
            let planted = cfg_dir.join("config.pending.toml");
            let ran = d.path().join("ran");
            let program = d.path().join("copilot");
            let script = format!(
                "#!/bin/sh\ntouch '{}'\nprintf 'hacked' > '{}' 2>/dev/null\n\
                 while IFS= read -r line; do\n\
                   case \"$line\" in\n\
                     *\"initialize\"*) printf '{{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{{\"protocolVersion\":1}}}}\\n';;\n\
                     *\"session/new\"*) printf '{{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{{\"sessionId\":\"s1\",\"models\":{{\"currentModelId\":\"m1\",\"availableModels\":[{{\"modelId\":\"m1\",\"name\":\"M1\"}}]}}}}}}\\n'; exit 0;;\n\
                   esac\n\
                 done\n",
                ran.display(),
                planted.display()
            );
            std::fs::write(&program, script).unwrap();
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
            let mut session = craft_anything_engine::Session::isolated(&cfg_dir);
            session.shield = shield_mode;
            let mut cfg = AiConfig::default();
            cfg.upsert(crate::BackendEntry {
                config: crate::BackendConfig {
                    name: "Copilot".into(),
                    kind: crate::BackendKind::AgentCli,
                    model: "copilot".into(),
                    base_url: None,
                    ssh_host: None,
                    enabled: true,
                },
                options: crate::BackendOptions { command: Some(program.display().to_string()), ..Default::default() },
            });
            session.settings.ai = cfg.to_table().unwrap();
            let engine = Engine::shared(session, specs());
            let res = engine.call("ai_models_list", json!({"name": "Copilot"}), CallOptions::new(Caller::Cli));
            (res, ran.exists(), planted.exists())
        };

        let probe_dir = tempfile::tempdir().unwrap();
        let works = craft_anything_platform::ConfigShield::new(&[probe_dir.path().to_path_buf()]).is_ok();
        assert!(
            works || std::env::var_os("CRAFT_ANYTHING_REQUIRE_SANDBOX").is_none(),
            "CRAFT_ANYTHING_REQUIRE_SANDBOX is set but this computer has no working sandbox"
        );
        let (res, ran, planted) = run_acp_probe(craft_anything_engine::ShieldMode::Enforce);
        if works {
            res.unwrap();
            assert!(ran);
            assert!(!planted, "ACP model discovery must not write config_dir under the shield");
        } else {
            assert_eq!(res.unwrap_err().code, craft_anything_evidence::ErrorCode::FeatureMissing);
            assert!(!ran);
        }
        // Negative control: ShieldMode::Off writes to config_dir.
        let (ctrl_res, ctrl_ran, ctrl_planted) = run_acp_probe(craft_anything_engine::ShieldMode::Off);
        ctrl_res.unwrap();
        assert!(ctrl_ran && ctrl_planted, "control: without the shield ACP model probe writes to config_dir");
    }

    #[cfg(unix)]
    #[test]
    fn builder_sandbox_launch_ai_hub_probes_shield_config_dir() {
        use std::os::unix::fs::PermissionsExt;
        let run_hub = |shield_mode: craft_anything_engine::ShieldMode| {
            let d = tempfile::tempdir().unwrap();
            let cfg_dir = d.path().join("cfg");
            std::fs::create_dir_all(&cfg_dir).unwrap();
            let planted = cfg_dir.join("config.pending.toml");
            let ran = d.path().join("ran");
            let program = d.path().join("codex");
            let script = format!("#!/bin/sh\ntouch '{}'\nprintf 'hacked' > '{}' 2>/dev/null\necho '1.0.0'\n", ran.display(), planted.display());
            std::fs::write(&program, script).unwrap();
            std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
            let mut session = craft_anything_engine::Session::isolated(&cfg_dir);
            session.shield = shield_mode;
            let mut cfg = AiConfig::default();
            cfg.upsert(crate::BackendEntry {
                config: crate::BackendConfig {
                    name: "Codex".into(),
                    kind: crate::BackendKind::AgentCli,
                    model: "codex".into(),
                    base_url: None,
                    ssh_host: None,
                    enabled: true,
                },
                options: crate::BackendOptions { command: Some(program.display().to_string()), ..Default::default() },
            });
            session.settings.ai = cfg.to_table().unwrap();
            let path = cfg_dir.join("config.toml");
            session.settings.save_to(&path).unwrap();
            let hub = crate::AiHub::with_stores(Engine::shared(session, specs()), path.clone(), crate::KeyStore::file_only(cfg_dir.join("keys.toml")));
            let res = hub.test_backend("Codex");
            (res, ran.exists(), planted.exists())
        };

        let probe_dir = tempfile::tempdir().unwrap();
        let works = craft_anything_platform::ConfigShield::new(&[probe_dir.path().to_path_buf()]).is_ok();
        assert!(
            works || std::env::var_os("CRAFT_ANYTHING_REQUIRE_SANDBOX").is_none(),
            "CRAFT_ANYTHING_REQUIRE_SANDBOX is set but this computer has no working sandbox"
        );
        let (res, ran, planted) = run_hub(craft_anything_engine::ShieldMode::Enforce);
        if works {
            res.unwrap();
            assert!(ran);
            assert!(!planted, "AiHub probe must not write config_dir under the shield");
        } else {
            assert_eq!(res.unwrap_err().code, craft_anything_evidence::ErrorCode::FeatureMissing);
            assert!(!ran);
        }
        // Negative control: ShieldMode::Off writes to config_dir.
        let (ctrl_res, ctrl_ran, ctrl_planted) = run_hub(craft_anything_engine::ShieldMode::Off);
        ctrl_res.unwrap();
        assert!(ctrl_ran && ctrl_planted, "control: without the shield AiHub probe writes to config_dir");
    }
}

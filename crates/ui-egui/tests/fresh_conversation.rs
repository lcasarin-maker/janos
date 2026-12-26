//! "Start a new builder conversation" on a project's page (#2436): the row is there for a project
//! the builder has worked on, its click saves the request through the tool, and the page then
//! says the next turn starts fresh instead of offering it again.

use craft_anything_ai::rebuild::{RunOptions, RunSet, StandIns, Started};
use craft_anything_ai::{AiConfig, BackendConfig, BackendEntry, BackendKind};
use craft_anything_engine::feed::{self, FeedItem};
use craft_anything_engine::workspace::{FRESH_CONVERSATION_NOTE, Status, TargetRef, Workspace};
use craft_anything_engine::{Consent, Engine};
use craft_anything_ui_egui::state::{CenterTab, Fill};
use craft_anything_ui_egui::{CraftApp, Route, demo};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use std::time::{Duration, Instant};

const ROW: &str = "Start a new builder conversation";
const ASKED: &str = "The builder's next turn starts a new conversation.";

/// The app on the desktop app's engine, with the AI layer's tools (demo::engine has only the engine's).
fn with_ai_tools() -> Harness<'static, CraftApp> {
    let mut session = craft_anything_engine::testing::session();
    session.settings.mode = craft_anything_engine::Mode::Beginner;
    session.settings.first_run_done = true;
    session.settings.language = "en".into();
    let engine = Engine::shared(session, craft_anything_ai::rebuild::tools::specs());
    let mut h = Harness::builder().with_size(egui::vec2(1280.0, 820.0)).with_max_steps(32).build_eframe(move |cc| {
        CraftApp::setup_context(&cc.egui_ctx);
        demo::app(engine)
    });
    h.run_steps(2);
    h
}

fn step_until(h: &mut Harness<'_, CraftApp>, what: &str, done: impl Fn(&Harness<'_, CraftApp>) -> bool) {
    let until = Instant::now() + Duration::from_secs(30);
    while !done(h) {
        assert!(Instant::now() < until, "{what}");
        h.step();
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_project_page_starts_a_new_builder_conversation() {
    let d = tempfile::Builder::new().prefix("ca").tempdir().unwrap();
    let mut ws = Workspace::create(d.path(), "Notes", "A notes app", TargetRef::None).unwrap();
    ws.manifest.agent_session = Some("session-1".into());
    ws.manifest.last_reply = "Made the list and the editor.".into();
    ws.save().unwrap();
    let mut h = with_ai_tools();
    h.state_mut().open_workspace(ws.clone());
    h.run_steps(4);
    assert!(h.query_all_by_label(ASKED).next().is_none(), "nothing asked yet");
    h.get_by_label(ROW).click();
    let until = Instant::now() + Duration::from_secs(30);
    while h.query_all_by_label(ASKED).next().is_none() || h.query_by_label(ROW).is_some() {
        assert!(Instant::now() < until, "the page never said the next turn starts fresh");
        h.step();
        std::thread::sleep(Duration::from_millis(20));
    }
    let saved = Workspace::open(&ws.root).unwrap().manifest;
    assert!(saved.fresh_conversation, "the request is saved in the project");
    assert_eq!(saved.agent_session.as_deref(), Some("session-1"), "nothing is deleted before the next turn");
}

#[test]
fn a_project_the_builder_never_worked_on_offers_no_new_conversation() {
    let d = tempfile::Builder::new().prefix("ca").tempdir().unwrap();
    let ws = Workspace::create(d.path(), "Notes", "A notes app", TargetRef::None).unwrap();
    let mut h = Harness::builder().with_size(egui::vec2(1280.0, 820.0)).with_max_steps(32).build_eframe(move |cc| {
        CraftApp::setup_context(&cc.egui_ctx);
        demo::app(demo::engine(craft_anything_engine::Mode::Beginner, true))
    });
    h.run_steps(2);
    h.state_mut().open_workspace(ws);
    h.run_steps(4);
    assert!(h.query_by_label(ROW).is_none(), "no conversation to start again");
}

/// #2436 review: an API builder paused before its first reply has only its transcript, and that
/// conversation can be started again too.
#[test]
fn a_project_with_only_an_api_transcript_offers_a_new_conversation() {
    let d = tempfile::Builder::new().prefix("ca").tempdir().unwrap();
    let ws = Workspace::create(d.path(), "Notes", "A notes app", TargetRef::None).unwrap();
    std::fs::write(ws.transcript_path(), "{}").unwrap();
    let mut h = Harness::builder().with_size(egui::vec2(1280.0, 820.0)).with_max_steps(32).build_eframe(move |cc| {
        CraftApp::setup_context(&cc.egui_ctx);
        demo::app(demo::engine(craft_anything_engine::Mode::Beginner, true))
    });
    h.run_steps(2);
    h.state_mut().open_workspace(ws);
    let until = Instant::now() + Duration::from_secs(30);
    while h.query_by_label(ROW).is_none() {
        assert!(Instant::now() < until, "the row never showed");
        h.step();
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// #2436 review: asking after a failed build, here from the command palette, shows on the open
/// project's page as the button does, and its line in the feed doesn't take "Try again" away.
#[test]
fn asking_from_the_palette_shows_on_the_page_and_keeps_try_again() {
    let d = tempfile::Builder::new().prefix("ca").tempdir().unwrap();
    let mut ws = Workspace::create(d.path(), "Notes", "A notes app", TargetRef::None).unwrap();
    ws.manifest.agent_session = Some("session-1".into());
    ws.manifest.status = Status::NeedsYou;
    ws.save().unwrap();
    feed::append(&ws, FeedItem::Error { message: "The builder stopped.".into(), remediation: None, log: None }).unwrap();
    let mut h = with_ai_tools();
    h.state_mut().open_workspace(ws.clone());
    step_until(&mut h, "the failed build never offered Try again", |h| h.query_by_label("Try again").is_some());

    let tool = craft_anything_ai::rebuild::tools::FRESH_CONVERSATION_TOOL;
    h.state_mut().run_tool(tool, serde_json::json!({"project": ws.root}), Route::Palette, Consent::Granted);
    step_until(&mut h, "the page never showed what the palette asked", |h| {
        h.query_all_by_label(ASKED).next().is_some() && h.query_all_by_label(FRESH_CONVERSATION_NOTE).next().is_some()
    });
    assert!(h.query_by_label("Try again").is_some(), "the failed build can still be tried again");
}

fn stand_in_builder(app: &mut CraftApp) -> StandIns {
    let backend =
        BackendConfig { name: "Stand-in".into(), kind: BackendKind::AgentCli, model: "claude-code".into(), base_url: None, ssh_host: None, enabled: true };
    let mut config = AiConfig::default();
    config.upsert(BackendEntry { config: backend.clone(), options: Default::default() });
    let runs = StandIns::new();
    app.hub.save_config(&config).unwrap();
    app.backends = vec![backend];
    app.settings.build.parallel = 1;
    app.runs = RunSet::new(1).with_starter(runs.starter());
    runs
}

#[test]
fn the_palette_refuses_a_new_conversation_while_the_desktop_builder_runs_or_waits() {
    let dir = tempfile::Builder::new().prefix("ca").tempdir().unwrap();
    let mut h = with_ai_tools();
    let runs = stand_in_builder(h.state_mut());

    for (name, expected) in [("Active", Started::Running), ("Queued", Started::Queued { position: 1 })] {
        let mut ws = Workspace::create(dir.path(), name, "A notes app", TargetRef::None).unwrap();
        ws.manifest.agent_session = Some("session-1".into());
        ws.save().unwrap();
        let app = h.state_mut();
        assert_eq!(app.runs.start(&app.hub, ws.clone(), RunOptions::default()).unwrap(), expected);
        let tool = craft_anything_ai::rebuild::tools::FRESH_CONVERSATION_TOOL;
        let alternate_path = ws.root.join("..").join(ws.root.file_name().unwrap());
        app.run_tool(tool, serde_json::json!({"project": alternate_path}), Route::Palette, Consent::Granted);
        step_until(&mut h, "the palette never returned the tool result", |h| {
            matches!(h.state().state.views.get(&CenterTab::Result), Some(Fill::Error(..) | Fill::Value(_)))
        });
        let result = h.state().state.views.get(&CenterTab::Result);
        assert!(matches!(result, Some(Fill::Error(message, _)) if message.contains("can't be changed now")), "{name}: {result:?}");
        assert!(!Workspace::open(&ws.root).unwrap().manifest.fresh_conversation, "{name}: the request was saved");
        assert!(!feed::load(&ws).iter().any(|item| matches!(item, FeedItem::Step { text, .. } if text == FRESH_CONVERSATION_NOTE)));
    }

    let started = runs.started();
    let active = &started[0];
    let app = h.state_mut();
    app.runs.get(active).unwrap().add_note("Add search".into(), "Add search".into(), Vec::new());
    assert!(runs.finish(active));
    let tool = craft_anything_ai::rebuild::tools::FRESH_CONVERSATION_TOOL;
    let alternate_path = active.join("..").join(active.file_name().unwrap());
    app.run_tool(tool, serde_json::json!({"project": alternate_path}), Route::Palette, Consent::Granted);
    assert_eq!(runs.started(), started, "requesting the restart must not launch the queued project");
    assert_eq!(app.runs.get(active).unwrap().queued(), 1);
    step_until(
        &mut h,
        "the palette never rejected the restart when a note was waiting",
        |h| matches!(h.state().state.views.get(&CenterTab::Result), Some(Fill::Error(message, _)) if message.contains("can't be changed now")),
    );
    assert!(!Workspace::open(active).unwrap().manifest.fresh_conversation);
}

#[test]
fn a_palette_restart_waiting_for_the_engine_keeps_the_projects_message_draft() {
    let dir = tempfile::Builder::new().prefix("ca").tempdir().unwrap();
    let ws = Workspace::create(dir.path(), "Notes", "A notes app", TargetRef::None).unwrap();
    let mut h = with_ai_tools();
    let app = h.state_mut();
    stand_in_builder(app);
    app.open_workspace(ws.clone());
    let engine = app.engine.clone();
    let session = engine.session();
    let tool = craft_anything_ai::rebuild::tools::FRESH_CONVERSATION_TOOL;
    app.run_tool(tool, serde_json::json!({"project": ws.root}), Route::Palette, Consent::Granted);
    app.state.project_input = "Add a search box".into();
    app.send_normal_message("Change the font".into());
    assert_eq!(app.state.project_input, "Add a search box");
    app.send_message();
    assert_eq!(app.state.project_input, "Add a search box");
    let next_job = app.jobs.next_id();
    app.state.make.request = "A calendar app".into();
    app.start_make();
    assert_eq!(app.jobs.next_id(), next_job, "Make must defer creating a project during the restart");
    assert_eq!(app.state.make.request, "A calendar app");
    assert!(!app.runs.is_busy(&ws.root));
    assert!(!Workspace::open(&ws.root).unwrap().manifest.fresh_conversation);
    drop(session);

    step_until(&mut h, "the palette didn't save the restart after the engine became free", |h| {
        matches!(h.state().state.views.get(&CenterTab::Result), Some(Fill::Value(_)))
    });
    assert!(Workspace::open(&ws.root).unwrap().manifest.fresh_conversation);
    assert_eq!(h.state().state.project_input, "Add a search box");
}

#[test]
fn a_finished_build_keeps_its_follow_up_until_a_palette_restart_finishes() {
    let dir = tempfile::Builder::new().prefix("ca").tempdir().unwrap();
    let idle = Workspace::create(dir.path(), "Notes", "A notes app", TargetRef::None).unwrap();
    let building = Workspace::create(dir.path(), "Calendar", "A calendar app", TargetRef::None).unwrap();
    let mut h = with_ai_tools();
    let app = h.state_mut();
    let runs = stand_in_builder(app);
    app.runs.start(&app.hub, building.clone(), RunOptions::default()).unwrap();
    let run = app.runs.get(&building.root).unwrap();
    run.add_note("Add search".into(), "Add search".into(), Vec::new());

    let engine = app.engine.clone();
    let session = engine.session();
    let tool = craft_anything_ai::rebuild::tools::FRESH_CONVERSATION_TOOL;
    app.run_tool(tool, serde_json::json!({"project": idle.root}), Route::Palette, Consent::Granted);
    assert!(runs.finish(&building.root));
    app.poll_run();
    assert_eq!(app.runs.get(&building.root).unwrap().queued(), 1);
    assert!(!app.runs.is_running(&building.root));
    drop(session);

    step_until(&mut h, "the finished build's note never started its follow-up", |h| h.state().runs.is_running(&building.root));
    assert_eq!(runs.started(), vec![building.root.clone(), building.root.clone()]);
    assert!(Workspace::open(&idle.root).unwrap().manifest.fresh_conversation);
    assert!(feed::load(&building).iter().any(|item| matches!(item, FeedItem::User(user) if user.text() == "Add search")));
}

use super::*;
use crate::session::Session;
use crate::tool::Caller;
use crate::workspace::TargetRef;
use serde_json::{Value, json};

fn run(tool: fn(&mut Ctx<'_>, Value) -> Result<ToolOutput, ToolError>, params: Value) -> Result<Value, ToolError> {
    let mut session = Session::new(crate::Settings::default());
    let progress = |_| {};
    let mut ctx = Ctx { tool: "t", session: &mut session, cancel: Default::default(), progress: &progress, caller: Caller::Cli };
    tool(&mut ctx, params).map(|o| o.to_json()["result"].clone())
}

fn project() -> (tempfile::TempDir, Workspace) {
    let d = tempfile::tempdir().unwrap();
    let ws = Workspace::create(d.path(), "Ratchet", "An app", TargetRef::None).unwrap();
    std::fs::create_dir_all(ws.root.join("app/src")).unwrap();
    std::fs::write(ws.root.join("app/src/a.rs"), "1\n2\n3\n").unwrap();
    (d, ws)
}

#[test]
fn tighten_writes_only_with_approval_and_check_then_follows_the_marks() {
    let (_d, ws) = project();
    let add = json!({"id": "size", "measure": "lines", "scope": ["app/src"]});
    let params = |approve| json!({"project": ws.root, "add": [add], "approve": approve});
    let proposed = run(project_quality_tighten, params(false)).unwrap();
    assert_eq!(proposed["written"], false);
    assert!(!ws.root.join(marks::MARKS_FILE).exists(), "without approve nothing is written");
    let written = run(project_quality_tighten, params(true)).unwrap();
    assert_eq!(written["written"], true);
    let check = |p| run(project_quality_check, json!({"project": p})).unwrap();
    assert_eq!(check(&ws.root)["outcome"], "passed");
    // A follow-up build grows the app: the stored mark, not a commit, catches it.
    std::fs::write(ws.root.join("app/src/b.rs"), "1\n").unwrap();
    let after = check(&ws.root);
    assert_eq!(after["outcome"], "failed");
    assert_eq!(after["findings"][0]["status"], "regressed");
    // Shrinking tightens the mark; growing back to the old size is then a regression.
    std::fs::remove_file(ws.root.join("app/src/a.rs")).unwrap();
    run(project_quality_tighten, json!({"project": ws.root, "approve": true})).unwrap();
    std::fs::write(ws.root.join("app/src/a.rs"), "1\n2\n3\n").unwrap();
    assert_eq!(check(&ws.root)["outcome"], "failed");
}

#[test]
fn an_approved_tighten_cannot_run_while_another_holds_the_marks() {
    let (_d, ws) = project();
    let add = json!({"id": "size", "measure": "lines", "scope": ["app/src"]});
    let params = |approve| json!({"project": ws.root, "add": [add], "approve": approve});
    // A run that loaded the marks earlier is still between its load and its save.
    let other = marks::lock(&ws.root).unwrap();
    let refused = run(project_quality_tighten, params(true)).unwrap_err();
    assert_eq!(refused.code, ErrorCode::TimedOut, "{refused:?}");
    assert!(!ws.root.join(marks::MARKS_FILE).exists(), "nothing was written over the other run's marks");
    // A proposal writes nothing, so it needs no lock.
    assert_eq!(run(project_quality_tighten, params(false)).unwrap()["written"], false);
    drop(other);
    assert_eq!(run(project_quality_tighten, params(true)).unwrap()["written"], true);
}

#[test]
fn check_says_could_not_run_when_a_needed_input_is_missing_and_errors_without_marks() {
    let (_d, ws) = project();
    assert_eq!(run(project_quality_check, json!({"project": ws.root})).unwrap_err().code, ErrorCode::NotFound);
    let add = json!({"id": "warn", "measure": "warnings", "scope": ["workspace"]});
    run(project_quality_tighten, json!({"project": ws.root, "add": [add], "warnings": 3, "approve": true})).unwrap();
    assert_eq!(run(project_quality_check, json!({"project": ws.root})).unwrap()["outcome"], "could_not_run");
    assert_eq!(run(project_quality_check, json!({"project": ws.root, "warnings": 3})).unwrap()["outcome"], "passed");
    assert_eq!(run(project_quality_check, json!({"project": ws.root, "warnings": 4})).unwrap()["outcome"], "failed");
}

#[test]
fn the_check_changes_nothing_and_both_tools_declare_their_effects() {
    let specs = specs();
    let effects = |id: &str| specs.iter().find(|s| s.id == id).unwrap().effects;
    assert!(effects("project_quality_check").read_only_hint());
    assert!(effects("project_quality_tighten").contains(Effects::WRITES_FILESYSTEM));
}

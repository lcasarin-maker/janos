//! A person's own project, edited in place with nothing to recreate. There's no original to
//! compare it with and nothing may be added to it for our sake (no `--screenshot` option, no
//! mechanics sheet), so it's judged by what it does for itself: its build, then its tests.

use super::super::baseline;
use super::super::check::{OwnTestsOutcome, own_build_check, own_tests_run};
use super::*;

pub struct OwnBuildCheck;

impl Check for OwnBuildCheck {
    fn id(&self) -> &'static str {
        CheckResult::BUILD
    }

    fn run(&self, cx: &mut CheckCx) -> Result<CheckResult, ToolError> {
        let (passed, note) =
            own_build_check(&cx.ws.app_dir(), cx.ws.app_place(), &cx.ws.manifest.stack, cx.ws.manifest.toolchain.as_deref(), cx.editor(), &cx.stop(), &[])?;
        Ok(CheckResult::new(self.id(), cx.round, passed, note))
    }
}

pub struct OwnTestsCheck;

impl OwnTestsCheck {
    pub const ID: &'static str = "own-tests";
}

impl Check for OwnTestsCheck {
    fn id(&self) -> &'static str {
        Self::ID
    }

    fn run(&self, cx: &mut CheckCx) -> Result<CheckResult, ToolError> {
        let app = cx.ws.app_dir();
        let tool = stacks::toolchain_for(&cx.ws.manifest.stack, cx.ws.manifest.toolchain.as_deref(), &app);
        // What the tests did before the request (R2.7), unless the person turned that off: a
        // test that was failing already isn't held against the build.
        let before = cx.worker.own_tests_baseline(&cx.ws.root);
        let run = match own_tests_run(&app, tool, 30, &cx.stop(), &[]) {
            Ok(run) => run,
            Err(e) => {
                // A run that couldn't finish holds nothing, but the record is still written
                // again: the project's code may have run.
                if e.code != ErrorCode::Cancelled
                    && let Err(record) = cx.worker.own_tests_checked(&cx.ws.root, cx.round, OwnTestsOutcome::Failed)
                {
                    log::warn!("couldn't write what the project's tests did before the request: {}", record.message);
                }
                return Err(e);
            }
        };
        let (outcome, note) = baseline::judge(before.as_ref(), tool.map_or("", |t| t.name.as_str()), run);
        cx.worker.own_tests_checked(&cx.ws.root, cx.round, outcome)?;
        // No suite declared: the check doesn't apply. A runner that found no tests isn't a pass:
        // it couldn't run, said as such.
        Ok(match outcome {
            OwnTestsOutcome::NotApplicable => CheckResult::not_applicable(self.id(), cx.round, note),
            OwnTestsOutcome::NoneFound => CheckResult::could_not_run(self.id(), cx.round, note),
            _ => CheckResult::new(self.id(), cx.round, outcome == OwnTestsOutcome::Passed, note),
        })
    }
}

/// What judges a person's own project, whatever kind it is.
pub(super) fn checks() -> Vec<Box<dyn Check>> {
    vec![Box::new(OwnBuildCheck), Box::new(OwnTestsCheck)]
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use craft_anything_engine::workspace::{ExistingFiles, OWN_TESTS_BASELINE};

    /// The record is written again after a run that couldn't be made, and may not be writable. The
    /// round still says why the tests didn't run.
    #[test]
    fn a_record_that_cannot_be_written_does_not_hide_why_the_tests_did_not_run() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("pom.xml"), "<project/>").unwrap();
        // A wrapper that is there and may not be run: Maven can't be started.
        std::fs::write(d.path().join("mvnw"), "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(d.path().join("mvnw"), std::fs::Permissions::from_mode(0o644)).unwrap();
        let ws = Workspace::create_at(d.path(), "Mine", "Add a form", TargetRef::None, Some(ExistingFiles::Edit)).unwrap();
        let worker = super::super::super::tests::check_worker(&ws, false);
        // Holds a record, then puts a folder where it is written.
        worker.own_tests_unchecked(&ws.root).unwrap();
        std::fs::remove_file(ws.root.join(OWN_TESTS_BASELINE)).unwrap();
        std::fs::create_dir(ws.root.join(OWN_TESTS_BASELINE)).unwrap();
        assert!(worker.own_tests_checked(&ws.root, 1, OwnTestsOutcome::Failed).is_err(), "the record can't be written");
        let mut cx = CheckCx { worker: &worker, ws: &ws, round: 1, until: None };
        let e = OwnTestsCheck.run(&mut cx).unwrap_err();
        assert!(e.message.starts_with("Couldn't run the tests:"), "{:?}: {}", e.code, e.message);
    }
}

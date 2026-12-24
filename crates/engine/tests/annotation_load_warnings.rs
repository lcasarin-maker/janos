//! Missing saved annotations are normal; unreadable saved annotations deserve a generic
//! warning without disclosing private data; readable ones load quietly. This binary installs its
//! own test logger.

use craft_anything_engine::Session;
use craft_anything_engine::project::{Project, Purpose};
use craft_anything_engine::session::Annotations;
use craft_anything_engine::target::Target;
use craft_anything_platform::sync::Mutex;
use std::sync::PoisonError;

struct Capture(Mutex<Vec<String>>);

impl log::Log for Capture {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }
    fn log(&self, record: &log::Record<'_>) {
        if record.level() == log::Level::Warn {
            self.0.lock().unwrap_or_else(PoisonError::into_inner).push(record.args().to_string());
        }
    }
    fn flush(&self) {}
}

static CAPTURE: Capture = Capture(Mutex::new(Vec::new()));

fn take_warnings() -> Vec<String> {
    std::mem::take(&mut *CAPTURE.0.lock().unwrap_or_else(PoisonError::into_inner))
}

#[test]
fn adding_a_target_warns_about_unreadable_annotations_but_not_missing_ones() {
    log::set_logger(&CAPTURE).expect("this test binary installs the only logger");
    log::set_max_level(log::LevelFilter::Warn);

    let dir = craft_anything_engine::testing::temp_dir();
    let project = Project::create(&dir.join("SYNTHETIC_PRIVATE_PROJECT.cany"), "P", Purpose::Education).unwrap();
    let mut session = Session::isolated(&dir.join("cfg"));
    session.open_project(project.clone()).unwrap();
    drop(take_warnings());

    let missing = Target::from_bytes(dir.join("missing-annotations.bin"), "missing-annotations.bin".into(), b"\x7fELF\x02\x01 one".to_vec());
    let id = session.add_target(missing);
    assert!(session.target(&id).unwrap().annotations.comments.is_empty());
    assert!(take_warnings().is_empty(), "no saved annotations is the normal first use");

    let corrupt_name = "SYNTHETIC_PRIVATE_TARGET.bin";
    let corrupt = Target::from_bytes(dir.join(corrupt_name), corrupt_name.into(), b"\x7fELF\x02\x01 two".to_vec());
    let saved = project.root.join("annotations");
    std::fs::create_dir_all(&saved).unwrap();
    let private_content = "SYNTHETIC_PRIVATE_ANNOTATION";
    std::fs::write(saved.join(format!("{}.json", corrupt.sha256)), serde_json::to_string(private_content).unwrap()).unwrap();
    let id = session.add_target(corrupt);
    assert!(session.target(&id).unwrap().annotations.comments.is_empty());
    let warnings = take_warnings();
    assert_eq!(warnings.len(), 1, "unreadable saved annotations are reported once");
    for marker in ["SYNTHETIC_PRIVATE_PROJECT", corrupt_name, private_content] {
        assert!(!warnings[0].contains(marker), "warning disclosed synthetic private data");
    }
    assert_eq!(warnings[0], "couldn't load the saved annotations");

    let valid = Target::from_bytes(dir.join("valid-annotations.bin"), "valid-annotations.bin".into(), b"\x7fELF\x02\x01 three".to_vec());
    let mut stored = Annotations::default();
    stored.comments.insert(0x1000, "saved earlier".into());
    project.save_annotations(&valid.sha256, &stored).unwrap();
    let id = session.add_target(valid);
    assert_eq!(session.target(&id).unwrap().annotations.comments.get(&0x1000).map(String::as_str), Some("saved earlier"));
    assert!(take_warnings().is_empty(), "readable saved annotations load quietly");
}

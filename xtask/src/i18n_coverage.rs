//! Audit literal UI lookup keys and engine tool titles against both Chinese catalogs.

use std::collections::BTreeSet;
use std::path::Path;
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};

#[derive(Default)]
struct Strings(BTreeSet<String>);

impl<'ast> Visit<'ast> for Strings {
    fn visit_expr_call(&mut self, _: &'ast syn::ExprCall) {}

    fn visit_expr_if(&mut self, expr: &'ast syn::ExprIf) {
        self.visit_block(&expr.then_branch);
        if let Some((_, otherwise)) = &expr.else_branch {
            self.visit_expr(otherwise);
        }
    }

    fn visit_lit_str(&mut self, s: &'ast syn::LitStr) {
        let value = s.value();
        if value.chars().any(|c| c.is_ascii_alphabetic()) {
            self.0.insert(value);
        }
    }
}

#[derive(Default)]
struct Lookups {
    strings: Strings,
    settings_rows: bool,
}

impl<'ast> Visit<'ast> for Lookups {
    fn visit_item_mod(&mut self, module: &'ast syn::ItemMod) {
        if module.ident != "tests" {
            visit::visit_item_mod(self, module);
        }
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let syn::Expr::Path(path) = &*call.func {
            let name = path.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
            let owner = path.path.segments.iter().rev().nth(1).map(|s| s.ident.to_string()).unwrap_or_default();
            let positions: &[usize] = match (owner.as_str(), name.as_str()) {
                (_, "tr" | "trf") => &[0],
                // These local Settings helpers translate both labels or only the title.
                ("", "row") if self.settings_rows => &[1, 2],
                ("", "row_with_subtitle") if self.settings_rows => &[1],
                ("widgets", "primary" | "link" | "suggestion" | "caption" | "pill" | "working" | "working_since" | "segmented" | "segmented_sized") => &[1],
                ("widgets", "named") => &[1],
                ("widgets", "name_resize_handle") => &[2],
                ("widgets", "primary_icon" | "primary_sized" | "secondary") => &[2],
                ("widgets", "toggle") => &[2],
                ("widgets", "choice_tile" | "big_card") => &[3, 4],
                ("widgets", "empty_state") => &[2, 3],
                ("icons", "button") => &[4],
                ("Button", "new") => &[1],
                _ => &[],
            };
            for &i in positions {
                if let Some(syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. })) = call.args.iter().nth(i) {
                    self.strings.visit_lit_str(s);
                }
                // Conditional literals in tr(if ...), and string arrays in segmented(...).
                if let Some(expr @ (syn::Expr::If(_) | syn::Expr::Array(_) | syn::Expr::Reference(_))) = call.args.iter().nth(i) {
                    self.strings.visit_expr(expr);
                }
            }
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if mac.path.segments.last().is_some_and(|segment| segment.ident == "format") {
            // The format string and ordinary argument literals are not translation keys.
            // Visit the parsed expressions so actual translation calls inside them are found.
            if let Ok(arguments) = mac.parse_body_with(Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated) {
                let mut nested = Lookups { settings_rows: self.settings_rows, ..Lookups::default() };
                for argument in arguments.iter().skip(1) {
                    nested.visit_expr(argument);
                }
                self.strings.0.extend(nested.strings.0);
            }
        }
    }
}

/// Compare every key the UI looks up against each catalogue, print what a catalogue is missing, and
/// report whether all of them resolve.
pub fn check(root: &Path) -> bool {
    let mut lookups = Lookups::default();
    let source = root.join("crates/ui-egui/src");
    let Ok(paths) = std::fs::read_dir(&source) else {
        eprintln!("i18n: can't read {}", source.display());
        return false;
    };
    for path in paths {
        let Ok(path) = path.map(|p| p.path()) else { return false };
        if path.extension().is_none_or(|e| e != "rs") || path.file_stem().is_some_and(|n| n == "demo" || n == "i18n" || n == "icon_data") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else { return false };
        let Ok(file) = syn::parse_file(&text) else {
            eprintln!("i18n: can't parse {}", path.display());
            return false;
        };
        lookups.settings_rows = path.file_stem().is_some_and(|name| name == "settings_ui");
        lookups.visit_file(&file);
    }
    for spec in craft_anything_engine::Registry::with_all_tools().all() {
        lookups.strings.0.insert(spec.title.to_string());
        lookups.strings.0.insert(spec.toolset.title().to_string());
    }
    let awaiting = match awaiting_entries(&source.join("i18n")) {
        Ok(keys) => keys,
        Err(error) => {
            eprintln!("i18n: {error}");
            return false;
        }
    };
    let mut catalogs = Vec::new();
    for code in ["zh-hans", "zh-hant", "ru", "ko", "cs", "de", "ka", "es", "it", "vi", "pt-br", "tr", "th", "et"] {
        let path = source.join("i18n").join(code);
        let Some(text) = catalog_text(&path) else {
            eprintln!("i18n: can't read {}", path.display());
            return false;
        };
        catalogs.push((code, catalog_keys(&text)));
    }
    let report = compare(&lookups.strings.0, &awaiting, &catalogs);
    for line in &report.problems {
        eprintln!("i18n: {line}");
    }
    for line in &report.counts {
        println!("{line}");
    }
    report.problems.is_empty()
}

/// A language's catalog files (`i18n/<code>/*.tsv`), joined in name order as `build.rs` joins them.
fn catalog_text(dir: &Path) -> Option<String> {
    // An entry that can't be read fails the check rather than leaving a file out.
    let mut files = std::fs::read_dir(dir).ok()?.map(|e| e.map(|e| e.path())).collect::<std::io::Result<Vec<_>>>().ok()?;
    files.retain(|p| p.extension().is_some_and(|x| x == "tsv"));
    files.sort();
    let mut text = String::new();
    for file in files {
        text.push_str(&std::fs::read_to_string(file).ok()?);
        text.push('\n');
    }
    Some(text)
}

/// The original pending list remains valid; new contributions use `awaiting-<contribution-sha256>.txt`.
const AWAITING: &str = "awaiting.txt";

/// Read every pending list, failing the check if any contribution cannot be read.
fn awaiting_entries(dir: &Path) -> Result<BTreeSet<String>, String> {
    let mut files = std::fs::read_dir(dir)
        .and_then(|entries| entries.map(|entry| entry.map(|entry| entry.path())).collect::<std::io::Result<Vec<_>>>())
        .map_err(|error| format!("can't read {}: {error}", dir.display()))?;
    files.retain(|path| {
        path.file_name()
            .map(|name| name.as_encoded_bytes())
            .is_some_and(|name| name != AWAITING.as_bytes() && name.get(..8).is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"awaiting")))
    });
    for file in &files {
        let name = file.file_name().map(|name| name.as_encoded_bytes()).unwrap_or_default();
        let valid = name
            .strip_prefix(b"awaiting-")
            .and_then(|name| name.strip_suffix(b".txt"))
            .is_some_and(|digest| digest.len() == 64 && digest.iter().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte)));
        if !valid {
            return Err(format!("invalid pending translation filename: {}", file.display()));
        }
    }
    files.push(dir.join(AWAITING));
    files.sort();
    let mut keys = BTreeSet::new();
    for file in files {
        let metadata = std::fs::symlink_metadata(&file).map_err(|error| format!("can't read {}: {error}", file.display()))?;
        if !metadata.is_file() {
            return Err(format!("pending translation list is not a regular file: {}", file.display()));
        }
        let text = std::fs::read_to_string(&file).map_err(|error| format!("can't read {}: {error}", file.display()))?;
        keys.extend(awaiting_keys(&text));
    }
    Ok(keys)
}

/// A catalog's keys, read as the app reads them (`i18n::parse`): a key with an empty translation
/// shows in English, so it isn't translated.
fn catalog_keys(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .filter_map(|l| l.split_once('\t'))
        .filter(|(k, v)| !k.is_empty() && !v.trim().is_empty())
        .map(|(k, _)| k.replace("\\n", "\n"))
        .collect()
}

/// One string per line, written as in a catalog; `#` starts a comment line.
fn awaiting_keys(text: &str) -> BTreeSet<String> {
    text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).map(|k| k.replace("\\n", "\n")).collect()
}

struct Report {
    problems: Vec<String>,
    counts: Vec<String>,
}

/// What each catalog is missing, leaving out the strings awaiting translation. An awaiting string
/// the UI no longer looks up, or one every catalog has now, is a problem too, so the list empties
/// as the translations land.
fn compare(lookups: &BTreeSet<String>, awaiting: &BTreeSet<String>, catalogs: &[(&str, BTreeSet<String>)]) -> Report {
    let mut problems = Vec::new();
    let mut counts = Vec::new();
    for key in awaiting.difference(lookups) {
        problems.push(format!("awaiting translation lists: {key:?} isn't shown anywhere; take it out of the list"));
    }
    for key in awaiting.intersection(lookups) {
        if catalogs.iter().all(|(_, keys)| keys.contains(key)) {
            problems.push(format!("awaiting translation lists: {key:?} is translated in every catalog now; take it out of the list"));
        }
    }
    for (code, keys) in catalogs {
        let missing: Vec<_> = lookups.difference(keys).collect();
        let (waiting, missing): (Vec<_>, Vec<_>) = missing.into_iter().partition(|k| awaiting.contains(*k));
        for key in &missing {
            problems.push(format!("{code}: missing {key:?}"));
        }
        counts.push(format!(
            "{code}: {} lookup keys checked, {} missing, {} awaiting translation ({} catalog entries)",
            lookups.len(),
            missing.len(),
            waiting.len(),
            keys.len()
        ));
    }
    Report { problems, counts }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_rendered_literals_without_machine_ids_or_arguments() {
        let file = syn::parse_file(
            r#"
            fn screen() {
                tr(if mode == "internal" { "Simple" } else { "Advanced" });
                widgets::primary_icon(ui, Some("play"), "Start", true);
                ui.add(widgets::Button::new(widgets::ButtonKind::Secondary, "Sign in").enabled(free));
                icons::button(ui, "x", 20.0, false, "Close");
                widgets::segmented(ui, &["One", "Two"], 0, 30.0);
                widgets::named(resp, &trf("Open {name}", &[("name", "sample.exe")]));
            }
            #[cfg(test)] mod tests { fn other() { tr("Test only"); } }
            "#,
        )
        .unwrap();
        let mut lookups = Lookups::default();
        lookups.visit_file(&file);
        assert_eq!(
            lookups.strings.0,
            ["Advanced", "Close", "One", "Open {name}", "Sign in", "Simple", "Start", "Two"].into_iter().map(str::to_string).collect()
        );
    }

    #[test]
    fn resize_handle_labels_are_translation_lookups_but_panel_ids_are_not() {
        let file = syn::parse_file(
            r#"
            fn screen() {
                crate::widgets::name_resize_handle(ui.ctx(), "wb-rail", "Resize the list");
                crate::widgets::name_resize_handle(ui.ctx(), "wb-right", "Resize the side panel");
                other::name_resize_handle(ui.ctx(), "other-panel", "Not translated");
            }
            #[cfg(test)] mod tests {
                fn other() {
                    crate::widgets::name_resize_handle(ui.ctx(), "test-panel", "Test only");
                }
            }
            "#,
        )
        .unwrap();
        let mut lookups = Lookups::default();
        lookups.visit_file(&file);
        assert_eq!(lookups.strings.0, set(&["Resize the list", "Resize the side panel"]));
    }

    fn set(keys: &[&str]) -> BTreeSet<String> {
        keys.iter().map(|k| k.to_string()).collect()
    }

    #[test]
    fn a_string_awaiting_translation_may_be_missing_until_every_catalog_has_it() {
        let shown = set(&["Open", "Wrap lines", "Copy"]);
        let catalogs = [("de", set(&["Open", "Copy"])), ("ko", set(&["Open"]))];
        // Missing "Copy" in ko is still a problem; "Wrap lines" is waiting.
        let r = compare(&shown, &set(&["Wrap lines"]), &catalogs);
        assert_eq!(r.problems, ["ko: missing \"Copy\""]);
        assert_eq!(r.counts[1], "ko: 3 lookup keys checked, 1 missing, 1 awaiting translation (1 catalog entries)");
        // Waiting for both: nothing to fix yet.
        assert!(compare(&shown, &set(&["Wrap lines", "Copy"]), &catalogs).problems.is_empty());
        // Translated everywhere, or no longer shown: the list must lose it.
        let r = compare(&shown, &set(&["Open", "Gone"]), &catalogs);
        // ...and "Wrap lines" and "Copy" are missing again, three times between them.
        assert_eq!(r.problems.len(), 5, "{:?}", r.problems);
        assert!(r.problems.iter().any(|p| p.contains("\"Gone\" isn't shown anywhere")));
        assert!(r.problems.iter().any(|p| p.contains("\"Open\" is translated in every catalog")));
    }

    #[test]
    fn the_awaiting_list_reads_like_a_catalog_key_column() {
        assert_eq!(awaiting_keys("# strings waiting\n\nWrap lines\nTwo\\nlines\n"), set(&["Wrap lines", "Two\nlines"]));
        assert_eq!(catalog_keys("# c\nOpen\tÖffnen\nTwo\\nlines\tx\n"), set(&["Open", "Two\nlines"]));
        // An empty translation shows in English, so it isn't one; nor is an indented comment.
        assert_eq!(catalog_keys("Open\t \n  # Close\tx\nCopy\tKopieren\n"), set(&["Copy"]));
    }

    // Canonical paths for two refs in contributor-one and the same ref in contributor-two.
    const FIRST_FRAGMENT: &str = "awaiting-020c3d473a39cbe91864477bbfdd22ca4f9cb30ab8bca40d6fd40a7aaa1cbdb7.txt";
    const SECOND_FRAGMENT: &str = "awaiting-fc48dc1f9f2efc8f37d094dc7c2dec6932ca4b587fdaf644f6f65814d810dda1.txt";
    const THIRD_FRAGMENT: &str = "awaiting-a99b7c45b4df5f5588e7b906d14ba804ec1fc8c12f0398a10bf1610f9264c897.txt";

    fn translation_fixture(root: &Path, screen: &str, legacy: &str) -> (std::path::PathBuf, BTreeSet<String>) {
        let source = root.join("crates/ui-egui/src");
        let i18n = source.join("i18n");
        std::fs::create_dir_all(&i18n).unwrap();
        std::fs::write(source.join("fixture.rs"), screen).unwrap();
        std::fs::write(i18n.join(AWAITING), legacy).unwrap();

        let mut translated = BTreeSet::new();
        for spec in craft_anything_engine::Registry::with_all_tools().all() {
            translated.insert(spec.title.to_string());
            translated.insert(spec.toolset.title().to_string());
        }
        let catalog: String = translated.iter().map(|key| format!("{}\tfixture\n", key.replace('\n', "\\n"))).collect();
        for code in ["zh-hans", "zh-hant", "ru", "ko", "cs", "de", "ka", "es", "it", "vi", "pt-br", "tr", "th", "et"] {
            let directory = i18n.join(code);
            std::fs::create_dir(&directory).unwrap();
            std::fs::write(directory.join("core.tsv"), &catalog).unwrap();
        }
        (i18n, translated)
    }

    #[test]
    fn concurrent_awaiting_entries_are_preserved() {
        let root = tempfile::tempdir().unwrap();
        let screen = r#"fn screen() {
            tr("Fixture pending first");
            tr("Fixture pending second");
            tr("Fixture pending third");
            tr("Fixture pending legacy");
        }"#;
        let (i18n, translated) = translation_fixture(root.path(), screen, "Fixture pending legacy\n");
        let screen_path = root.path().join("crates/ui-egui/src/fixture.rs");
        let first = i18n.join(FIRST_FRAGMENT);
        let second = i18n.join(SECOND_FRAGMENT);
        let third = i18n.join(THIRD_FRAGMENT);
        std::fs::write(&first, "Fixture pending first\n").unwrap();
        std::fs::write(&second, "# independent contribution\nFixture pending first\nFixture pending second\n").unwrap();
        std::fs::write(&third, "# same ref in another fork\nFixture pending first\nFixture pending third\n").unwrap();
        assert!(check(root.path()), "all independent contributions and the legacy list must be used");

        std::fs::write(&screen_path, format!(r#"{screen} fn extra() {{ tr("Fixture ordinary missing"); }}"#)).unwrap();
        assert!(!check(root.path()), "an unlisted missing key must fail");
        std::fs::write(&screen_path, screen).unwrap();
        std::fs::write(&first, "Fixture pending first\nFixture no longer shown\n").unwrap();
        assert!(!check(root.path()), "an obsolete pending entry must fail");
        let translated_key = translated.first().unwrap().replace('\n', "\\n");
        std::fs::write(&first, format!("Fixture pending first\n{translated_key}\n")).unwrap();
        assert!(!check(root.path()), "a fully translated pending entry must fail");
        std::fs::write(&first, "Fixture pending first\n").unwrap();
        assert!(check(root.path()));
    }

    #[test]
    fn format_arguments_preserve_pending_translation_lookups() {
        let root = tempfile::tempdir().unwrap();
        let screen = r#"fn screen() {
            format!("Fixture raw format {} {label}", tr("Fixture legacy key"), label = tr("Fixture fragment key"));
            std::format!("{} {}", trf("Fixture named {count}", &[("count", "Fixture raw argument")]), other("Fixture machine text"));
            format!("{}", format!("{}", tr("Fixture nested key")));
        }"#;
        let (i18n, _) = translation_fixture(root.path(), screen, "Fixture legacy key\n");
        let fragment = i18n.join(FIRST_FRAGMENT);
        std::fs::write(&fragment, "Fixture fragment key\nFixture named {count}\nFixture nested key\n").unwrap();
        assert!(check(root.path()), "pending lookup keys inside format arguments must remain valid");

        std::fs::write(&fragment, "Fixture fragment key\nFixture named {count}\n").unwrap();
        assert!(!check(root.path()), "an unlisted lookup inside a nested format must fail");
        std::fs::write(&fragment, "Fixture fragment key\nFixture named {count}\nFixture nested key\nFixture raw argument\n").unwrap();
        assert!(!check(root.path()), "ordinary interpolated strings are not translation keys");
    }

    #[test]
    fn settings_row_labels_follow_their_translation_contract() {
        let root = tempfile::tempdir().unwrap();
        let screen = r#"fn screen() {
            row(ui, "Fixture translated title", "Fixture translated subtitle", |ui| {});
            row_with_subtitle(ui, "Fixture dynamic title", "Fixture raw subtitle", |ui| {});
            row_with_subtitle(ui, "Fixture second title", &tr("Fixture explicit subtitle"), |ui| {});
            other::row(ui, "Fixture foreign title", "Fixture foreign subtitle", |ui| {});
        }"#;
        let unrelated = r#"fn other() { row(ui, "Fixture unrelated title", "Fixture unrelated subtitle", |ui| {}); }"#;
        let (i18n, _) = translation_fixture(root.path(), unrelated, "");
        std::fs::write(root.path().join("crates/ui-egui/src/settings_ui.rs"), screen).unwrap();
        let fragment = i18n.join(FIRST_FRAGMENT);
        let pending = "Fixture translated title\nFixture translated subtitle\nFixture dynamic title\nFixture second title\nFixture explicit subtitle\n";
        std::fs::write(&fragment, pending).unwrap();
        assert!(check(root.path()), "settings row keys must count and unrelated arguments must not");

        for key in ["Fixture translated title", "Fixture translated subtitle", "Fixture dynamic title", "Fixture explicit subtitle"] {
            let removed = pending.replace(&format!("{key}\n"), "");
            std::fs::write(&fragment, removed).unwrap();
            assert!(!check(root.path()), "unlisted settings lookup {key} must fail");
        }
        for key in ["Fixture raw subtitle", "Fixture unrelated title", "Fixture foreign title"] {
            std::fs::write(&fragment, format!("{pending}{key}\n")).unwrap();
            assert!(!check(root.path()), "non-lookup {key} must not become a valid pending key");
        }
    }

    #[test]
    fn combined_awaiting_keys_are_unique() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path();
        std::fs::write(path.join(AWAITING), "Legacy\nShared\n").unwrap();
        std::fs::write(path.join(FIRST_FRAGMENT), "First\nShared\n").unwrap();
        std::fs::write(path.join(SECOND_FRAGMENT), "Second\nShared\n").unwrap();
        std::fs::write(path.join(THIRD_FRAGMENT), "Third\nShared\n").unwrap();
        assert_eq!(awaiting_entries(path).unwrap(), set(&["Legacy", "First", "Second", "Third", "Shared"]));
    }

    #[test]
    fn invalid_awaiting_names_are_rejected() {
        let root = tempfile::tempdir().unwrap();
        let (i18n, _) = translation_fixture(root.path(), "fn screen() {}", "");
        assert!(check(root.path()));
        for name in [
            "awaiting-.txt".to_owned(),
            "awaiting-feature.txt".to_owned(),
            FIRST_FRAGMENT.to_uppercase(),
            FIRST_FRAGMENT.replace(".txt", ".tmp"),
            "awaiting-other".to_owned(),
        ] {
            let path = i18n.join(&name);
            std::fs::write(&path, "").unwrap();
            assert!(!check(root.path()), "invalid fragment {name} must fail");
            std::fs::remove_file(path).unwrap();
        }
        assert!(check(root.path()));
    }

    #[test]
    fn unreadable_awaiting_fragments_are_rejected() {
        let root = tempfile::tempdir().unwrap();
        let (i18n, _) = translation_fixture(root.path(), "fn screen() {}", "");
        assert!(check(root.path()));
        let fragment = i18n.join(FIRST_FRAGMENT);
        std::fs::create_dir(&fragment).unwrap();
        assert!(!check(root.path()), "a fragment that is a directory must fail");
        std::fs::remove_dir(&fragment).unwrap();
        std::fs::write(&fragment, [0xff]).unwrap();
        assert!(!check(root.path()), "an invalid UTF-8 fragment must fail");
        std::fs::remove_file(&fragment).unwrap();
        assert!(check(root.path()));
    }

    /// The list in the repository parses, so CI's check reads what's committed.
    #[test]
    fn the_committed_list_is_readable() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates/ui-egui/src/i18n").join(AWAITING);
        assert!(std::fs::read_to_string(path).is_ok());
    }
}

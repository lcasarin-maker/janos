use craft_anything_analysis::function_match::{BodyStatus, MatchMethod, match_programs};
use craft_anything_disasm::{Image, Limits, NoControl, Program};
use craft_anything_testkit::program_facts::{elf_with_functions, plain_body};
use std::sync::Arc;

fn build(functions: &[(&str, u32)]) -> (Image, Program) {
    let functions: Vec<_> = functions.iter().map(|(name, value)| (*name, plain_body(*value))).collect();
    let image = Image::parse(Arc::from(elf_with_functions(&functions))).unwrap();
    let program = Program::analyze(&image, &Limits::default(), &NoControl).unwrap();
    (image, program)
}

#[test]
fn duplicate_symbols_pair_only_when_bytes_match() {
    let (left_image, left) =
        build(&[("copies", 1), ("copies", 1), ("different", 2), ("different", 3), ("mixed", 4), ("_RNvCsaaaa_4dupe3fun", 6), ("_RNvCsbbbb_4dupe3fun", 6)]);
    let (right_image, right) = build(&[
        ("copies", 1),
        ("copies", 1),
        ("different", 7),
        ("different", 8),
        ("mixed", 9),
        ("mixed", 4),
        ("_RNvCscccc_4dupe3fun", 6),
        ("_RNvCsdddd_4dupe3fun", 6),
    ]);
    assert_eq!((left.functions.len(), right.functions.len()), (7, 8));
    let matched = match_programs((&left_image, &left), (&right_image, &right), &NoControl).unwrap();
    let group = |name: &str| matched.ambiguous.iter().find(|group| group.left.iter().any(|member| member.name == name)).unwrap();
    for name in ["copies", "_RNvCsaaaa_4dupe3fun"] {
        let copies = group(name);
        assert_eq!(copies.method, MatchMethod::IdenticalBytes, "identical copies must be distinguished from name-only ambiguity");
        assert_eq!((copies.left.len(), copies.right.len()), (2, 2));
    }
    let different = group("different");
    assert_eq!(different.method, MatchMethod::ExactName);
    assert_eq!((different.left.len(), different.right.len()), (2, 2));
    assert_eq!(matched.pairs.len(), 1, "only an unambiguous identical body is paired");
    let pair = &matched.pairs[0];
    assert_eq!(
        (pair.left.name.as_str(), pair.right.name.as_str(), pair.method, pair.body),
        ("mixed", "mixed", MatchMethod::IdenticalBytes, BodyStatus::Identical)
    );
    assert!(matched.only_left.is_empty());
    assert_eq!(matched.only_right.len(), 1);
    assert_eq!(matched.only_right[0].name, "mixed");

    // Removing two equal copies must not turn a previously ambiguous Rust name into a
    // high-confidence singleton pair with different bodies in the next name stage.
    let name = "_RNvCsaaaa_4dupe3fun";
    let (left_image, left) = build(&[(name, 10), (name, 10), (name, 11)]);
    let (right_image, right) = build(&[(name, 10), (name, 10), (name, 12)]);
    let matched = match_programs((&left_image, &left), (&right_image, &right), &NoControl).unwrap();
    assert!(matched.pairs.is_empty(), "a singleton left over from a duplicate name is still ambiguous");
    assert_eq!(matched.ambiguous.len(), 2);
    let copies = matched.ambiguous.iter().find(|g| g.method == MatchMethod::IdenticalBytes).unwrap();
    assert_eq!((copies.left.len(), copies.right.len()), (2, 2));
    let unknown = matched.ambiguous.iter().find(|g| g.method == MatchMethod::ExactName).unwrap();
    assert_eq!((unknown.left.len(), unknown.right.len()), (1, 1));
    assert!(matched.only_left.is_empty() && matched.only_right.is_empty());

    let (right_image, right) = build(&[(name, 10), (name, 10), ("_RNvCsbbbb_4dupe3fun", 12)]);
    let matched = match_programs((&left_image, &left), (&right_image, &right), &NoControl).unwrap();
    assert!(matched.pairs.is_empty(), "another compiler hash must not give an incompatible residual a high-confidence match");
    let unknown = matched.ambiguous.iter().find(|g| g.method == MatchMethod::NameWithoutHash).unwrap();
    assert_eq!((unknown.left.len(), unknown.right.len()), (1, 1));
    assert!(matched.only_left.is_empty() && matched.only_right.is_empty());
}

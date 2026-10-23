use super::*;
use laser_core::{FileId, diag::Diagnostics};

fn checked(source: &str) -> (Vec<File>, laser_sema::Tables) {
    let mut diagnostics = Diagnostics::new();
    let (file, _) = laser_syntax::parse_file(FileId(0), source, 0, &mut diagnostics);
    let tables = laser_sema::check_package(std::slice::from_ref(&file), &mut diagnostics);
    assert!(!diagnostics.has_errors(), "{:?}", diagnostics.items);
    (vec![file], tables)
}
#[test]
fn embedding_keeps_calls_and_inout_and_refuses_unreached_branches() {
    let (files, tables) = checked(
        "fn add(inout x: i53) { x += 1 }\ntest \"inout\" { let mut x = 1\n add(x)\n assert x == 2 }",
    );
    let text = lean_emit::emit(&files, &tables, "fixture").unwrap();
    assert!(text.contains(".call"));
    assert!(text.contains(", true, false)"));
    let (files, tables) = checked("test \"float\" { if false { let x = 1.0 } }");
    assert!(
        lean_emit::emit(&files, &tables, "fixture")
            .unwrap_err()
            .message
            .contains("type outside")
    );
}
#[test]
fn no_tests_and_contracts_are_explicit_refusals() {
    let (files, tables) = checked("fn f() -> i53 { 1 }");
    assert!(
        lean_emit::emit(&files, &tables, "fixture")
            .unwrap_err()
            .message
            .contains("no test")
    );
    let (files, tables) =
        checked("fn f(x: i53) -> i53 requires x > 0 { x }\ntest \"contract\" { assert f(1) == 1 }");
    assert!(
        lean_emit::emit(&files, &tables, "fixture")
            .unwrap_err()
            .message
            .contains("contracted")
    );
}
#[test]
fn lean_subcommands_reject_unknown_flags() {
    let parse =
        |xs: &[&str]| crate::args::parse(&xs.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert!(parse(&["lean", "p", "--bogus"]).is_err());
    assert!(parse(&["verify", "p", "extra"]).is_err());
    assert!(parse(&["lean", "p", "-o", "p.lean"]).is_ok());
}

#[test]
fn lean_strings_escape_control_characters_with_fixed_width_hex() {
    assert_eq!(
        lean_emit::string("\0\u{7f}\n\"\\λ"),
        "\"\\u0000\\u007f\\n\\\"\\\\λ\""
    );
}

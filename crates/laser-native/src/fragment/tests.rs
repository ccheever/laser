use super::*;
use laser_core::{FileId, diag::Diagnostics};

fn checked(text: &str) -> (Vec<File>, Tables) {
    let mut diags = Diagnostics::new();
    let (f, _) = laser_syntax::parse_file(FileId(0), text, 0, &mut diags);
    let files = vec![f];
    let tables = laser_sema::check_package(&files, &mut diags);
    assert!(!diags.has_errors(), "{:?}", diags.items);
    (files, tables)
}
fn refuses(text: &str, code: &str) {
    let (files, tables) = checked(text);
    let ds = check(&files, &tables, "entry").err().expect("must refuse");
    assert!(ds.iter().any(|d| d.code == code), "{ds:?}");
    assert!(
        ds.iter()
            .all(|d| d.message.contains("Rewrite:") && d.message.contains("caller chain:")),
        "{ds:?}"
    );
}

#[test]
fn rejects_type_even_in_unreachable_branch() {
    refuses(
        "fn entry() {\n if false {\n let x = 1.5\n }\n}\n",
        "E_FRAGMENT_TYPE",
    );
}
#[test]
fn rejects_allocation_effect() {
    refuses("fn entry() {\n let xs = [1, 2]\n}\n", "E_FRAGMENT_EFFECT");
}
#[test]
fn rejects_construct() {
    refuses(
        "fn entry() {\n loop {\n break\n }\n}\n",
        "E_FRAGMENT_CONSTRUCT",
    );
}
#[test]
fn rejects_call_cycle() {
    refuses(
        "fn entry() { helper() }\nfn helper() { entry() }\n",
        "E_FRAGMENT_CALL",
    );
}
#[test]
fn rejects_missing_loop_bound() {
    refuses(
        "fn entry() {\n let mut i = 0\n while i < 2 {\n i += 1\n }\n}\n",
        "E_FRAGMENT_BOUND",
    );
}
#[test]
fn rejects_wrong_predicate_identity() {
    refuses(
        "#[id(\"wrong\")]\nfn digit(c: u8) -> bool { c == 48 }\nfn entry() -> bool { digit(48) }\n",
        "E_FRAGMENT_PRIMITIVE",
    );
}
#[test]
fn rejects_unlisted_builtin() {
    refuses(
        "fn entry(x: u32) -> u32 { x.popcount() }\n",
        "E_FRAGMENT_CALL",
    );
}
#[test]
fn rejects_aliasing_inout() {
    refuses(
        "fn edit(inout a: i53, inout b: i53) { a += b }\nfn entry() {\n let mut x = 0\n edit(x, x)\n}\n",
        "E_FRAGMENT_CALL",
    );
}
#[test]
fn rejects_later_read_of_reserved_root_but_accepts_earlier_snapshot() {
    refuses(
        "fn edit(inout a: i53, b: i53) { a += b }\nfn entry() {\n let mut x = 1\n edit(x, x + 1)\n}\n",
        "E_FRAGMENT_CALL",
    );
    let (files, tables) = checked(
        "fn edit(a: i53, inout b: i53) { b += a }\nfn entry() {\n let mut x = 1\n edit(x + 1, x)\n}\n",
    );
    assert!(check(&files, &tables, "entry").is_ok());
}
#[test]
fn rejects_shared_borrow_overlapping_mutable_buffer() {
    refuses(
        "fn edit(a: List<u8>, inout b: List<u8>) { b[0] = a[0] }\nfn entry(inout xs: List<u8>) { edit(xs, xs) }\n",
        "E_FRAGMENT_CALL",
    );
}
#[test]
fn collects_independent_failures_through_an_unreachable_helper() {
    let (files, tables) = checked(
        "fn helper() {\n let x = 1.5\n loop { break }\n}\nfn entry() {\n if false { helper() }\n while false { break }\n}\n",
    );
    let ds = check(&files, &tables, "entry").err().unwrap();
    for code in [
        "E_FRAGMENT_TYPE",
        "E_FRAGMENT_CONSTRUCT",
        "E_FRAGMENT_BOUND",
    ] {
        assert!(ds.iter().any(|d| d.code == code), "{ds:?}");
    }
    assert!(
        ds.iter().any(|d| d.message.contains("entry -> helper")),
        "{ds:?}"
    );
}
#[test]
fn refuses_vacuous_loop_invariant() {
    refuses(
        "fn entry() {\n let mut i = 2\n while i > 0 invariant true decreases i { i -= 1 }\n}\n",
        "E_FRAGMENT_BOUND",
    );
}
#[test]
fn checks_cold_assert_message_calls() {
    refuses(
        "fn message() -> string { \"bad\" }\nfn entry() {\n assert true, message()\n}\n",
        "E_FRAGMENT_CONSTRUCT",
    );
}
#[test]
fn lexer_closure_is_accepted() {
    let texts = [
        include_str!("../../../../showcase/lexer/fragment/lexer.lsr"),
        include_str!("../../../../showcase/lexer/fragment/scan.lsr"),
        include_str!("../../../../showcase/lexer/fragment/number.lsr"),
    ];
    let mut diags = Diagnostics::new();
    let mut files = vec![];
    let mut next = 0;
    for (i, text) in texts.iter().enumerate() {
        let (f, n) = laser_syntax::parse_file(FileId(i as u32), text, next, &mut diags);
        next = n;
        files.push(f);
    }
    let tables = laser_sema::check_package(&files, &mut diags);
    assert!(!diags.has_errors(), "{:?}", diags.items);
    let checked = check(&files, &tables, "lex_spans").unwrap_or_else(|ds| panic!("{ds:?}"));
    assert!(checked.lexer_contract().is_ok());
    let mut sources = SourceMap::new();
    for (name, text) in ["lexer.lsr", "scan.lsr", "number.lsr"].iter().zip(texts) {
        sources.add(*name, text);
    }
    let print = || {
        checked
            .print(
                &sources,
                Provenance {
                    source: "source",
                    semantics: "pending",
                    relation: "pending",
                    check_access: false,
                },
            )
            .unwrap_or_else(|ds| panic!("{ds:?}"))
    };
    let first = print();
    let second = print();
    assert_eq!(first.modules, second.modules);
    assert_eq!(first.functions, 18);
    assert!(first.modules.values().all(|m| m.lines().count() <= 1500));
}

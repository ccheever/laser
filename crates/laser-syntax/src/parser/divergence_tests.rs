use super::syntax_tests::roundtrip;
use super::*;
use laser_core::divergence::LEDGER;
use std::collections::BTreeSet;

const CASES: &[(&str, &str, &str, &str)] = &[
    (
        "D001",
        "E_UNEXPECTED_CHARACTER",
        "fn f() { let x = 1; x }",
        "newline",
    ),
    ("D002", "E_UNEXPECTED_TOKEN", "const X = A::B", "`.`"),
    (
        "D003",
        "E_UNEXPECTED_TOKEN",
        "struct Pair { a: i53, b: i53 }",
        "value type",
    ),
    ("D004", "E_UNEXPECTED_TOKEN", "fn f(x: &T) {}", "inout x: T"),
    (
        "D005",
        "E_UNEXPECTED_TOKEN",
        "fn f() { if let Some(x) = value {} }",
        "match",
    ),
    (
        "D006",
        "E_UNEXPECTED_TOKEN",
        "use a::b::c",
        "import a.b.{c}",
    ),
    (
        "D007",
        "E_UNEXPECTED_CHARACTER",
        "fn f() -> T { value; }",
        "last expression is the value",
    ),
    (
        "D008",
        "E_UNEXPECTED_TOKEN",
        "fn f() { println!(1) }",
        "console.print",
    ),
    (
        "D009",
        "E_UNEXPECTED_TOKEN",
        "pub(crate) fn f() {}",
        "pub or private",
    ),
    (
        "D010",
        "E_UNEXPECTED_TOKEN",
        "fn f(mut x: T) {}",
        "inout x: T",
    ),
    (
        "D011",
        "E_UNEXPECTED_TOKEN",
        "fn f(x: dyn Trait) {}",
        "enum or function value",
    ),
    ("D012", "E_UNEXPECTED_TOKEN", "fn f<'a, T>(x: T) {}", "@r"),
    (
        "D017",
        "E_UNEXPECTED_TOKEN",
        "fn f() { let x; x = 1 }",
        "let x =",
    ),
    (
        "D018",
        "E_UNEXPECTED_CHARACTER",
        "fn f() { return; }",
        "return",
    ),
    (
        "D019",
        "E_UNEXPECTED_TOKEN",
        "fn f<T>(x: T) where T: Eq {}",
        "inline T: Bound",
    ),
    (
        "D030",
        "E_UNEXPECTED_TOKEN",
        "const X = Point { n: 1, ..base }",
        "{ ..base, field: value }",
    ),
];

#[test]
fn every_rust_spelling_names_its_divergence_and_laser_form() {
    let mut emitted = BTreeSet::new();
    for &(id, code, source, form) in CASES {
        let mut d = Diagnostics::new();
        let (file, _) = parse_file(FileId(0), &format!("{source}\nfn next() {{}}"), 0, &mut d);
        let diagnostic = d
            .items
            .iter()
            .find(|d| d.divergence == Some(id))
            .unwrap_or_else(|| panic!("{source}: missing {id}: {d:?}"));
        assert_eq!(diagnostic.code, code, "{source}");
        assert!(
            diagnostic.message.contains(form),
            "{source}: {diagnostic:?}"
        );
        assert_eq!(file.items.last().unwrap().name().unwrap().name, "next");
        assert_eq!(file.items.len(), 2, "should recover the item: {source}");
        for diagnostic in d.items {
            let id = diagnostic
                .divergence
                .expect("no generic cascades for these spellings");
            assert!(LEDGER.iter().any(|entry| entry.id == id));
            emitted.insert(id);
        }
    }
    assert_eq!(emitted, CASES.iter().map(|case| case.0).collect());
    // Check the emission sites as well, so a newly added ID must join this coverage.
    let sources = [
        include_str!("../lexer.rs"),
        include_str!("divergences.rs"),
        include_str!("items.rs"),
        include_str!("types.rs"),
        include_str!("expr.rs"),
    ];
    for source in sources {
        for quoted in source.split('"').skip(1).step_by(2) {
            if quoted.len() == 4
                && quoted.starts_with('D')
                && quoted[1..].bytes().all(|b| b.is_ascii_digit())
            {
                assert!(emitted.contains(quoted), "uncovered emission of {quoted}");
            }
        }
    }
}

#[test]
fn borrowed_types_lifetimes_and_where_clauses_recover() {
    for (source, ids) in [
        ("fn f(x: &mut T) {}", vec!["D004"]),
        ("fn f<'a>(x: &'a mut T) {}", vec!["D012", "D004", "D012"]),
        ("type X = Wrapper<'a, T>", vec!["D012"]),
        ("fn f(x: 'a T) {}", vec!["D012"]),
        ("fn f(x: &dyn Trait) {}", vec!["D004", "D011"]),
        ("fn f<T> where T: Eq (x: T) {}", vec!["D019"]),
        ("fn f<T>(x: T) -> T where T: Eq + Clone { x }", vec!["D019"]),
        ("fn f<T>(x: T) -> T where\nT: Eq { x }", vec!["D019"]),
        (
            "fn f<T, U>(x: T) -> T\nwhere T: Eq, U: Clone,\n{ x }",
            vec!["D019"],
        ),
    ] {
        let mut d = Diagnostics::new();
        let (file, _) = parse_file(FileId(0), source, 0, &mut d);
        assert_eq!(
            d.items
                .iter()
                .map(|d| d.divergence.unwrap_or("missing"))
                .collect::<Vec<_>>(),
            ids,
            "{source}: {d:?}"
        );
        assert_eq!(file.items.len(), 1, "{source}: {d:?}");
        roundtrip(&crate::print_file(&file));
    }
    roundtrip(
        "type Positive = i53 where self > 0\nfn f(x: Positive) -> (i53 where self > 0) { x }",
    );
    roundtrip("fn f() { 'a: loop { break 'a } }");
    roundtrip("fn f(x: i53, y: i53) { x & y\n!false }");
}

#[test]
fn error_recovery_forms_remain_printable() {
    for source in [
        "use a::b::{c, d}",
        "use a::b as c",
        "pub(crate) struct Pair<T> { a: T }",
        "fn f(mut x: T) { x = value; return; }",
        "fn f() { logger::println!(\"hi\"); }",
        "const X = `text ${ println!(1) }`",
        "fn broken() { if let Some(x) = y {} }\nstruct Next { x: i53 }\nuse a::b::c",
    ] {
        let mut d = Diagnostics::new();
        let (file, _) = parse_file(FileId(0), source, 0, &mut d);
        assert!(d.has_errors(), "Rust syntax was accepted: {source}");
        assert!(!file.items.is_empty(), "{source}: {d:?}");
        roundtrip(&crate::print_file(&file));
    }
}

#[test]
fn semicolons_keep_statement_boundaries_and_precise_spans() {
    let source = "fn f() -> i53 { let x = 1; let y = 2; x + y; // comment\n}\nfn g() { return; }";
    let mut d = Diagnostics::new();
    let (file, _) = parse_file(FileId(0), source, 0, &mut d);
    assert_eq!(
        d.items.iter().map(|d| d.divergence).collect::<Vec<_>>(),
        vec![Some("D001"), Some("D001"), Some("D007"), Some("D018")]
    );
    for diagnostic in d.items {
        assert_eq!(
            &source[diagnostic.span.start as usize..diagnostic.span.end as usize],
            ";"
        );
    }
    let ItemKind::Fn(f) = &file.items[0].kind else {
        panic!()
    };
    let FnBody::Block(b) = &f.body else { panic!() };
    assert_eq!(b.stmts.len(), 3);
    roundtrip(&crate::print_file(&file));
    roundtrip(
        "const X = \"; :: struct &T if let use println!( pub(crate) dyn 'a where\"\n// ; ::\n",
    );
}

#[test]
fn independent_rust_spellings_report_together() {
    let source = CASES
        .iter()
        .map(|case| case.2)
        .collect::<Vec<_>>()
        .join("\n");
    let mut d = Diagnostics::new();
    parse_file(FileId(0), &source, 0, &mut d);
    let emitted = d
        .items
        .iter()
        .filter_map(|d| d.divergence)
        .collect::<BTreeSet<_>>();
    assert_eq!(emitted, CASES.iter().map(|case| case.0).collect(), "{d:?}");
}

#[test]
fn if_let_recovery_keeps_following_statements_and_else_branches() {
    let source = "fn f() { if let Some(x) = value { x } else { 0 }\nlet y = 1\ny }\nfn next() {}";
    let mut d = Diagnostics::new();
    let (file, _) = parse_file(FileId(0), source, 0, &mut d);
    assert_eq!(file.items.len(), 2, "{d:?}");
    let ItemKind::Fn(f) = &file.items[0].kind else {
        panic!()
    };
    let FnBody::Block(body) = &f.body else {
        panic!()
    };
    assert_eq!(body.stmts.len(), 3);
    assert!(
        d.items.iter().all(|d| d.divergence == Some("D005")),
        "{d:?}"
    );
    roundtrip(&crate::print_file(&file));
}

#[test]
fn deferred_bindings_name_d017_and_preserve_the_block() {
    for source in [
        "fn f() { let x; x = 1 }",
        "fn f() { let x\nlet y = 1\ny }",
        "fn f() { let x }",
    ] {
        let mut d = Diagnostics::new();
        let (file, _) = parse_file(FileId(0), source, 0, &mut d);
        assert!(
            d.items.iter().any(|d| d.divergence == Some("D017")),
            "{source}: {d:?}"
        );
        assert_eq!(file.items.len(), 1);
        roundtrip(&crate::print_file(&file));
    }
}

#[test]
fn rust_record_update_recovery_skips_nested_literal_contents() {
    let mut d = Diagnostics::new();
    let (file, _) = parse_file(
        FileId(0),
        "const X = Point { n: 1, ..make({ 2 }) }\nfn next() {}",
        0,
        &mut d,
    );
    assert_eq!(file.items.len(), 2);
    assert_eq!(d.items.len(), 1, "{d:?}");
    assert_eq!(d.items[0].divergence, Some("D030"));
    roundtrip(&crate::print_file(&file));
}

#[test]
fn doubled_reference_tokens_report_d004_and_recover_the_type() {
    for ty in ["&&T", "&&mut T", "&&&T"] {
        let mut d = Diagnostics::new();
        let (file, _) = parse_file(
            FileId(0),
            &format!("fn f(x: {ty}) {{}}\nfn next() {{}}"),
            0,
            &mut d,
        );
        assert_eq!(file.items.len(), 2, "{d:?}");
        assert!(
            d.items.iter().all(|d| d.divergence == Some("D004")),
            "{d:?}"
        );
        assert!(!d.items.is_empty());
        roundtrip(&crate::print_file(&file));
    }
}

#[test]
fn macro_groups_name_d008_and_recover_all_delimiters() {
    for expression in ["vec![1]", "include!{ \"path\" }", "println!(f([1], { 2 }))"] {
        let source = format!("fn f() {{ {expression}\nlet later = 1\nlater }}\nfn next() {{}}");
        let mut d = Diagnostics::new();
        let (file, _) = parse_file(FileId(0), &source, 0, &mut d);
        assert_eq!(file.items.len(), 2, "{d:?}");
        assert_eq!(d.items.len(), 1, "{d:?}");
        assert_eq!(d.items[0].divergence, Some("D008"));
        roundtrip(&crate::print_file(&file));
    }
}

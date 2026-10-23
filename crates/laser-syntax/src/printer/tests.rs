use super::*;
use crate as syntax;
#[path = "../../tests/support/formatter.rs"]
pub(super) mod invariants;
use laser_core::{FileId, diag::Diagnostics};

fn format(source: &str) -> String {
    let mut diagnostics = Diagnostics::new();
    let (file, _) = crate::parse_file(FileId(0), source, 0, &mut diagnostics);
    assert!(!diagnostics.has_errors(), "{:?}", diagnostics.items);
    print_file_with_source(&file, source)
}

fn assert_format(source: &str, expected: &str) {
    let first = format(source);
    // Joined lines now hoist: expected layouts must never split program text.
    assert_eq!(first, expected);
    invariants::assert_preserved(source, &first);
}

#[test]
fn ordinary_comments_precede_their_items_and_statements() {
    assert_format(
        "// module\n#[profile(systems)]\nfn f() {}\n",
        "// module\n#[profile(systems)]\n\nfn f() {}\n",
    );
    assert_format(
        "// module\nfn f(){\n// explain\nlet x=1\n// result\nx\n}\n// next\nfn g(){}\n// end\n",
        "// module\nfn f() {\n  // explain\n  let x = 1\n  // result\n  x\n}\n\n// next\nfn g() {}\n// end\n",
    );
}

#[test]
fn ordinary_trailing_comments_stay_on_their_lines() {
    assert_format(
        "fn f(){ // body\nlet x=1 // explain\nx // result\n} // item\n",
        "fn f() { // body\n  let x = 1 // explain\n  x // result\n} // item\n",
    );
    assert_format(
        "fn f(x:i53, // parameter\n// next parameter\ny:i53){}\n",
        "// parameter\n// next parameter\nfn f(x: i53, y: i53) {}\n",
    );
}

#[test]
fn comments_at_block_ends_and_in_empty_blocks_survive() {
    assert_format(
        "fn f(){\nif true { // empty\n// inner end\n}\n// outer end\n}\n",
        "fn f() {\n  // empty\n  // inner end\n  if true {}\n// outer end\n}\n",
    );
    assert_format("// alone\r\n// last", "// alone\n// last\n");
}

#[test]
fn expression_comments_are_hoisted_without_reading_literal_contents_as_trivia() {
    assert_format(
        "fn f(){\nlet x=call(1, // argument\n// another argument\n2)\nlet s=\"// string\"\nlet b=b\"// bytes\"\nlet t=`// literal ${call(1, // hole\n2)}`\n}\n",
        "fn f() {\n  // argument\n  // another argument\n  let x = call(1, 2)\n  let s = \"// string\"\n  let b = b\"// bytes\"\n  // hole\n  let t = `// literal ${call(1, 2)}`\n}\n",
    );
}

#[test]
fn hoisted_record_end_comments_take_the_statements_indentation() {
    assert_format(
        "value type Pair = { n: i53 }\nfn f() {\n  let p = Pair {\n    n: 1,\n    // keep\n  }\n}\n",
        "value type Pair = {\n  n: i53,\n}\n\nfn f() {\n  // keep\n  let p = Pair {n: 1}\n}\n",
    );
}

#[test]
fn parameter_attribute_comments_hoist_before_the_item() {
    assert_format(
        "fn f(\n  #[noescape] // first\n  a: fn(),\n  #[noescape] // second\n  b: fn()\n) {}",
        "// first\n// second\nfn f(#[noescape] a: fn(), #[noescape] b: fn()) {}\n",
    );
}

#[test]
fn projection_and_patch_comments_hoist_before_the_item() {
    for suffix in [".", ".patch "] {
        assert_format(
            &format!("value type Q = P{suffix}{{\n  n\n  // selection end\n}}"),
            &format!("// selection end\nvalue type Q = P{suffix}{{ n }}\n"),
        );
    }
}

#[test]
fn projection_comments_before_braces_and_inside_renames_are_idempotent() {
    for suffix in [".", ".patch "] {
        let prefix = "value type P = {\n  n: i53,\n}\n\n";
        for comment in ["// keep", "// keep {"] {
            assert_format(
                &format!("value type P = {{ n: i53 }}\nvalue type Q = P{suffix}{comment}\n{{ n }}"),
                &format!("{prefix}{comment}\nvalue type Q = P{suffix}{{ n }}\n"),
            );
        }
        if suffix == "." {
            assert_format(
                "value type Q = P.\n// before brace\n{ n }",
                "// before brace\nvalue type Q = P.{ n }\n",
            );
        }
    }
    assert_format(
        "value type Q = P.{ alias: // renamed\nn }",
        "// renamed\nvalue type Q = P.{ alias: n }\n",
    );
    assert_format(
        "value type Q = P.{ alias:\n// renamed\nn }",
        "// renamed\nvalue type Q = P.{ alias: n }\n",
    );
}

#[test]
fn joined_declarations_and_else_comments_hoist_without_splitting() {
    assert_format("fn f<T, // kind\nU>() {}", "// kind\nfn f<T, U>() {}\n");
    assert_format(
        "fn f() ! {\n  Read, // effect\n  Write\n} {}",
        "// effect\nfn f() ! {Read, Write} {}\n",
    );
    assert_format(
        "fn f() {\nif true {} // keep\nelse {}\n}",
        "fn f() {\n  // keep\n  if true {} else {}\n}\n",
    );
    // Binary operator continuations retain their existing authored layout.
    assert_format(
        "fn f() {\nlet x = a < // comparison\nb\n}",
        "fn f() {\n  let x = a < // comparison\n    b\n}\n",
    );
}

#[test]
fn identical_attributes_keep_comments_with_their_own_items() {
    assert_format(
        "#[derive(Eq)] // first\n#[id(\"a\")] value type A = {}\n#[derive(Eq)] // second\n#[id(\"b\")] value type B = {}",
        "#[id(\"a\")]\n#[derive(Eq)] // first\nvalue type A = {}\n\n#[id(\"b\")]\n#[derive(Eq)] // second\nvalue type B = {}\n",
    );
    assert_format(
        "impl T {\n#[derive(Eq)] // first\n#[id(\"a\")] fn a(self) {}\n#[derive(Eq)] // second\n#[id(\"b\")] fn b(self) {}\n}",
        "impl T {\n  #[id(\"a\")]\n  #[derive(Eq)] // first\n  fn a(self) {}\n\n  #[id(\"b\")]\n  #[derive(Eq)] // second\n  fn b(self) {}\n}\n",
    );
}

#[test]
fn comments_before_paired_bindings_hoist_before_the_item() {
    assert_format(
        "fn f() {\nlet x = 1,\n// explain y\ny = 2\n}",
        "// explain y\nfn f() {\n  let x = 1\n  let y = 2\n}\n",
    );
}

#[test]
fn comments_keep_record_fields_doc_comments_and_existing_identities() {
    assert_format(
        "#[derive(Eq)] // derive\n#[id(\"kept\")] // identity\nvalue type Pair = { n: i53 }\n",
        "#[id(\"kept\")] // identity\n#[derive(Eq)] // derive\nvalue type Pair = {\n  n: i53,\n}\n",
    );
    let source = "// record\n/// docs\n#[derive(Eq)] #[id(\"kept\")] value type Pair={\n// field\nn:i53, // number\n// record end\n}\n";
    assert_format(
        source,
        "// record\n/// docs\n#[id(\"kept\")]\n#[derive(Eq)]\nvalue type Pair = {\n  // field\n  n: i53, // number\n// record end\n}\n",
    );
    let mut diagnostics = Diagnostics::new();
    let (mut file, _) = crate::parse_file(FileId(0), source, 0, &mut diagnostics);
    crate::assign_ids(&mut file, "source.lsr");
    crate::assign_forms(&mut file);
    let first = print_file_with_source(&file, source);
    assert!(first.contains("#[id(\"kept\")]"));
    assert!(first.contains("value type Pair"));
    invariants::assert_preserved(source, &first);
}

#[test]
fn comment_boundaries_roundtrip_with_generated_ids_and_forms() {
    let source = "#[profile(systems)]\n/// docs\n#[derive(Eq)] #[id(\"kept\")] type Pair = { n: i53, m: i53 }\nfn f(n: i53) -> i53 {\nlet x = call(n, (1 + 2))\nif true { x } else { 0 }\n}\nfn g() {}\nvalue type Q = Pair.{ alias: n, m }\nfn generic<T, U>() ! {Read, Write} {}\nimpl Pair {\n#[derive(Eq)] fn a(self) {}\n#[derive(Eq)] fn b(self) {}\n}\nfn paired() { let x = 1, y = 2 }\n";
    let tokens = crate::lex(FileId(0), source, &mut Diagnostics::new());
    let mut checked = 0;
    for token in tokens {
        if matches!(token.kind, crate::token::TokenKind::DocComment(_)) {
            continue;
        }
        for comment in [" // boundary\n", "\n// boundary\n"] {
            let mut input = source.to_string();
            input.insert_str(token.span.end as usize, comment);
            let mut diagnostics = Diagnostics::new();
            let (mut file, _) = crate::parse_file(FileId(0), &input, 0, &mut diagnostics);
            if diagnostics.has_errors() {
                continue;
            }
            crate::assign_ids(&mut file, "source.lsr");
            crate::assign_forms(&mut file);
            let first = print_file_with_source(&file, &input);
            assert_eq!(first.matches("// boundary").count(), 1, "{input}\n{first}");
            invariants::assert_preserved(&input, &first);
            checked += 1;
        }
    }
    assert!(
        checked > 50,
        "only checked {checked} valid comment positions"
    );
}

#[test]
fn canonical_layout_and_identity_order() {
    let src = "/// documentation  \n#[derive(Eq)] #[id(\"x\")] pub fn f(a:i53)->i53{\nmatch a{0=>1,_=>a+1}\n}\nconst X=0xFF\n";
    let mut d = Diagnostics::new();
    let (file, _) = crate::parse_file(FileId(0), src, 0, &mut d);
    assert!(d.items.is_empty());
    invariants::assert_preserved(src, &print_file_with_source(&file, src));
    assert_eq!(
        print_file(&file),
        "/// documentation\n#[id(\"x\")]\n#[derive(Eq)]\npub fn f(a: i53) -> i53 {\n  match a {\n    0 => 1,\n    _ => a + 1,\n  }\n}\n\nconst X = 255\n"
    );
}

#[test]
fn template_hole_comments_never_escape_into_literal_text() {
    assert_format(
        "fn f() { let t = `a ${(1 // hole\n)} b\nc` }",
        "fn f() {\n  // hole\n  let t = `a ${1} b\\nc`\n}\n",
    );
    // Even a line ending inside a block in a hole has an open template.
    let source = "fn f() { let t = `a ${ {\nlet x = 1 // nested hole\nx\n} } b` }";
    let first = format(source);
    invariants::assert_preserved(source, &first);
    assert!(first.contains("  // nested hole\n  let t ="), "{first}");
}

#[test]
fn removed_parentheses_cannot_separate_a_binary_operator_from_its_lhs() {
    let source = "const X = (1 // left\n) + 2";
    let first = format(source);
    invariants::assert_preserved(source, &first);
    assert!(first.starts_with("// left\nconst X = 1 +"), "{first}");
}

#[test]
fn nested_impl_member_comments_hoist_to_the_enclosing_statement() {
    assert_format(
        "impl T { fn f(self) { let n = call(1, // nested\n2) } }",
        "impl T {\n  fn f(self) {\n    // nested\n    let n = call(1, 2)\n  }\n}\n",
    );
}

#[test]
fn duplicate_comment_texts_are_all_preserved() {
    assert_format(
        "fn f<T, // same\nU>() ! {Read, // same\nWrite} {}",
        "// same\n// same\nfn f<T, U>() ! {Read, Write} {}\n",
    );
}

#[test]
fn own_line_comments_in_template_holes_use_the_following_output_line() {
    assert_format(
        "fn f() { let t = `a ${a +\n// own hole\nb}` }",
        "fn f() {\n  let t = `a ${a +\n    // own hole\n    b}`\n}\n",
    );
}

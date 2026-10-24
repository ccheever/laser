use super::*;
use laser_core::{FileId, diag::Diagnostics};
use laser_syntax::ast::File;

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

#[test]
fn assertion_evidence_is_positional_even_with_repeated_names() {
    let path = project().join("corpus/assertion_occurrences.lsr");
    let c = load(path.to_str().unwrap()).unwrap();
    assert_eq!(c.errors(), 0);
    let reports = crate::test_support::reports(&c, None, None);
    assert_eq!(reports.len(), 3);
    for (report, expected) in reports.iter().zip(["[0,1]", "[1,2]", "[0,1]"]) {
        let verdict = portable(&c, report).unwrap();
        assert_eq!(verdict.get("status").and_then(Json::as_str), Some("failed"));
        assert_eq!(verdict.get("values"), Some(&Json::parse(expected).unwrap()));
    }
    let mut missing = reports[0].clone();
    missing.assertion_values = None;
    assert!(
        portable(&c, &missing)
            .unwrap_err()
            .contains("comparison unknown")
    );
}

#[test]
fn assertion_operand_slots_survive_recursion_and_trace_exhaustion() {
    let (files, tables) = checked(
        r#"
fn f(n: i53) -> i53 {
  if n == 0 { return 1 }
  assert n == f(n - 1)
  2
}
test "recursive occurrences" { f(3) }
test "capture bound" {
  let n = 1
  assert n == { let mut i = 0
    while i < 300 { i += 1 }
    2 }
}
test "short circuit" { assert false && f(3) == 0 }
"#,
    );
    let reports = laser_pilot::run_tests(&files, &tables, None);
    assert_eq!(reports.len(), 3);
    for (report, expected) in reports.iter().zip(["[3,2]", "[1,2]", "[false]"]) {
        assert_eq!(report.status, "failed");
        assert_eq!(
            report.assertion_values,
            Json::parse(expected).unwrap().as_array().map(<[_]>::to_vec)
        );
    }
    let trap = reports[1]
        .trace
        .iter()
        .find(|j| j.get("kind").and_then(Json::as_str) == Some("trap"))
        .unwrap();
    assert_eq!(
        trap.get("subexpressions")
            .and_then(Json::as_array)
            .unwrap()
            .len(),
        256
    );
}

#[test]
fn inferred_and_nested_views_are_explicit_refusals() {
    for (source, reason) in [(
        include_str!("../../../../semantics/corpus/inferred_view.lsr"),
        "stored view binding",
    )] {
        let (files, tables) = checked(source);
        for report in laser_pilot::run_tests(&files, &tables, None) {
            assert_eq!(report.status, "passed", "{report:?}");
        }
        let refusal = lean_emit::emit(&files, &tables, "fixture").unwrap_err();
        assert!(refusal.message.contains(reason), "{refusal:?}");
    }
    // Scoped aggregate results are rejected by today's checker. Exercise the
    // extractor's recursive result fence too, so relaxing that checker cannot
    // silently admit snapshots without backing semantics.
    let (files, mut tables) =
        checked("fn pair() -> (i53, i53) { (1, 7) }\ntest \"result\" { pair() }");
    let def = tables
        .defs
        .iter()
        .position(|d| d.name == "pair" && d.span.is_some())
        .unwrap();
    let signature = tables
        .fn_sigs
        .get_mut(&laser_sema::DefId(def as u32))
        .unwrap();
    signature.ret = laser_sema::Ty::Tuple(vec![
        laser_sema::Ty::View {
            mutable: false,
            elem: Box::new(laser_sema::Ty::Int(laser_sema::types::IntKind::I53)),
        },
        laser_sema::Ty::Int(laser_sema::types::IntKind::I53),
    ]);
    let refusal = lean_emit::emit(&files, &tables, "fixture").unwrap_err();
    assert!(refusal.message.contains("view results"), "{refusal:?}");
}

#[test]
fn refusal_inventory_follows_calls_and_unexecuted_branches_without_callee_values() {
    let (files, tables) = checked(
        r#"
fn hidden() { if false { let x: f64 = 1.0 } }
fn middle() { hidden() }
fn ordinary(x: i53) -> i53 { x + 1 }
fn uncalled() { let x: f64 = 2.0 }
const LIMIT: i53 = 3
test "first closure" { middle() }
test "second closure" { hidden() }
test "supported closure" {
  assert Some(ordinary(1)) == Some(2)
  assert i53.try_from(3 as i64) == Some(3)
}
// Reviewer B: Pilot passed; constant paths must appear in the inventory.
test "constant" { assert LIMIT == 3 }
// Pilot passed; a bare function path is a value even outside a let binding.
test "function value" { ordinary }
// Earlier tuple payload failures must not hide later constant/function paths.
test "hidden constant path" { (1.0, LIMIT) }
test "hidden function path" { (1.0, ordinary) }
"#,
    );
    assert!(
        laser_pilot::run_tests(&files, &tables, None)
            .iter()
            .all(|r| r.status == "passed")
    );
    let (tests, reasons) = lean_emit::refusal_counts(&files, &tables);
    assert_eq!(tests, 7);
    assert_eq!(reasons.len(), 3, "{reasons:?}");
    assert_eq!(reasons.get("type outside stage 0: Float(F64)"), Some(&4));
    assert_eq!(
        reasons.get("constant or first-class function value"),
        Some(&2)
    );
    assert!(
        reasons
            .iter()
            .any(|(reason, count)| reason.starts_with("type outside stage 0: Fn") && *count == 2)
    );
    assert!(lean_emit::emit(&files, &tables, "fixture").is_err());
}

#[test]
fn shorthand_record_payloads_are_checked_even_in_unexecuted_branches() {
    for source in [
        // Reviewer A's program: Pilot passed; the float payload is unexecuted.
        r#"
value type R = { number: f64 }
test "unsupported shorthand payload" {
  let r: Option<R> = None
  match r {
    Some({number}) => {},
    None => {},
  }
}
"#,
        // Pilot passed. A constant outside the closure isolates construction:
        // no float literal or explicit binding can refuse before the shorthand.
        r#"
value type R = { number: f64 }
const number: f64 = 1.0
test "unsupported shorthand construction" {
  if false { let r = R {number} }
}
"#,
    ] {
        let (files, tables) = checked(source);
        assert!(
            laser_pilot::run_tests(&files, &tables, None)
                .iter()
                .all(|r| r.status == "passed")
        );
        let refusal = lean_emit::emit(&files, &tables, "fixture").unwrap_err();
        assert_eq!(refusal.message, "type outside stage 0: Float(F64)");
        let (_, reasons) = lean_emit::refusal_counts(&files, &tables);
        assert_eq!(reasons.get(&refusal.message), Some(&1));
    }
}

#[test]
fn builtin_value_records_and_missing_record_layouts_are_explicit_refusals() {
    // Reviewer B's program: Pilot passed; Caps itself is outside the slice.
    let (files, tables) = checked(
        "fn count(caps: Caps) -> i53 { 1 }\ntest \"caps param\" { assert count(Caps.fake()) == 1 }",
    );
    assert!(
        laser_pilot::run_tests(&files, &tables, None)
            .iter()
            .all(|r| r.status == "passed")
    );
    let (_, reasons) = lean_emit::refusal_counts(&files, &tables);
    assert_eq!(reasons.get("type `Caps` is outside stage 0"), Some(&1));

    // Option<Caps> needs no capability producer: the type fence must suffice.
    let (files, tables) = checked("test \"caps type\" { let caps: Option<Caps> = None }");
    assert_eq!(
        lean_emit::emit(&files, &tables, "fixture")
            .unwrap_err()
            .message,
        "type `Caps` is outside stage 0"
    );

    let (files, mut tables) =
        checked("value type R = { x: i53 }\ntest \"layout\" { let r = R {x: 1} }");
    let def = laser_sema::DefId(
        tables
            .defs
            .iter()
            .position(|d| d.name == "R" && d.span.is_some())
            .unwrap() as u32,
    );
    tables.fields.remove(&def);
    assert_eq!(
        lean_emit::emit(&files, &tables, "fixture")
            .unwrap_err()
            .message,
        "record has no checked field layout"
    );
}

#[test]
fn recursive_record_cases_and_portable_record_assertions_use_pilot_evidence() {
    let source = include_str!("../../../../semantics/corpus/value_records.lsr");
    let (files, tables) = checked(source);
    lean_emit::emit(&files, &tables, "fixture").unwrap();
    let reports = laser_pilot::run_tests(&files, &tables, None);
    assert_eq!(reports.len(), 5);
    assert!(reports[..4].iter().all(|r| r.status == "passed"));
    assert_eq!(reports[4].status, "failed");
    let c = load(project().join("corpus/value_records.lsr").to_str().unwrap()).unwrap();
    let verdict = portable(&c, &reports[4]).unwrap();
    assert_eq!(
        verdict.get("values").map(crate::conformance::normalize),
        Some(crate::conformance::normalize(
            &Json::parse(r#"[{"x":1,"label":"a"},{"x":2,"label":"b"}]"#,).unwrap()
        ))
    );
    for source in [
        include_str!("../../../../semantics/corpus/recursive_records.lsr"),
        include_str!("../../../../semantics/corpus/lexer_text_lists.lsr"),
    ] {
        let (files, tables) = checked(source);
        lean_emit::emit(&files, &tables, "fixture").unwrap();
        assert!(
            laser_pilot::run_tests(&files, &tables, None)
                .iter()
                .all(|r| r.status == "passed")
        );
    }
}

#[test]
fn shallow_functions_preserve_control_and_use_eval_only_as_a_witness() {
    let (files, tables) = checked(
        r#"
fn add(inout x: i53) { x += 1 }
test "control" {
  let mut x = 0
  for i in 0..2 { if i == 0 { continue }
    add(x) }
  assert x == 1
  assert false || true
}
"#,
    );
    let emitted = lean_emit::emit_shallow(&files, &tables, "test").unwrap();
    let functions = emitted
        .split("-- Draft [inferred]: shallow functions")
        .nth(1)
        .unwrap()
        .split("def validation")
        .next()
        .unwrap();
    assert!(!functions.contains("eval "));
    for term in [
        "Shallow.forLoop",
        "Shallow.branch",
        "Shallow.call",
        "Shallow.assign",
        "Shallow.operands",
        "throw .continueE",
    ] {
        assert!(functions.contains(term), "{term}");
    }
    assert!(emitted.contains("example : validation = true := by native_decide"));
    assert!(emitted.contains("def source_add"));
    assert!(emitted.contains("def params_add"));
}

#[test]
fn shallow_refuses_unexecuted_and_uncalled_unsupported_code() {
    for source in [
        "test \"dead branch\" { if false { let x = 1.0 } }",
        "fn uncalled() { let x = 1.0 }\ntest \"empty\" {}",
        "fn f(x: i53) -> i53 ensures result > 0 { x }\ntest \"contract\" { f(1) }",
    ] {
        let (files, tables) = checked(source);
        assert!(lean_emit::emit_shallow(&files, &tables, "test").is_err());
    }
}

#[test]
fn shallow_emission_retains_absolute_indices_and_modified_guards() {
    for limit in [8, 9] {
        let source = format!(
            "fn decode(input: []u8, offset: size) -> Option<u8> {{ if input.len() - offset < {limit} {{ return None }}\n Some(input[offset]) }}\ntest \"guard\" {{ let _ = decode([1], 0) }}"
        );
        let (files, tables) = checked(&source);
        let emitted = lean_emit::emit_shallow(&files, &tables, "test").unwrap();
        assert!(emitted.contains(&format!("Shallow.lit (.int .size {limit})")));
        assert!(emitted.contains("Shallow.index (Shallow.read"));
    }
}

#[test]
fn open_validation_and_missing_shallow_tables_are_explicit() {
    let (files, tables) = checked(include_str!(
        "../../../../semantics/corpus/prove_review.lsr"
    ));
    let emitted = lean_emit::emit_shallow(&files, &tables, "test").unwrap();
    assert!(emitted.contains("Shallow.agrees (evalBlock 1000000 program es) (shallowOpenTest"));
    assert!(
        emitted
            .contains("def shallowOpenTest9 (fuel : Nat) : Shallow.Action := (Shallow.openBlock")
    );
    let (files, mut tables) = checked("test \"clone\" { let xs = [1]\n let ys = xs.clone() }");
    let mut exprs = Vec::new();
    crate::query_support::body(
        &files[0].items[0],
        &mut |e| exprs.push(e.clone()),
        &mut |_| {},
    );
    let clone = exprs
        .iter()
        .find(|e| matches!(e.kind, laser_syntax::ast::ExprKind::MethodCall { .. }))
        .unwrap();
    tables.methods.remove(&clone.id);
    assert!(
        lean_emit::shallow_expression(clone, &tables)
            .unwrap_err()
            .message
            .contains("method resolution")
    );
    let (files, tables) = checked(include_str!(
        "../../../../semantics/corpus/record_enum_refusal.lsr"
    ));
    let mut exprs = Vec::new();
    crate::query_support::body(
        &files[0].items[1],
        &mut |e| exprs.push(e.clone()),
        &mut |_| {},
    );
    let record = exprs
        .iter()
        .find(|e| matches!(e.kind, laser_syntax::ast::ExprKind::Record { .. }))
        .unwrap();
    assert!(lean_emit::shallow_expression(record, &tables).is_err());
}

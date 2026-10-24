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

fn compilation(source: &str) -> Compilation {
    let mut sources = laser_core::SourceMap::new();
    sources.add("evidence.lsr", source);
    Compilation::from_inputs(
        crate::input::Inputs {
            sources,
            in_memory: true,
            paths: vec!["evidence.lsr".into()],
            canonical_paths: vec!["evidence.lsr".into()],
            revision: "fixture".into(),
        },
        true,
    )
    .unwrap()
}
#[test]
fn embedding_keeps_calls_and_inout_and_refuses_unreached_branches() {
    let (files, tables) = checked(
        "fn add(inout x: i53) { x += 1 }\ntest \"inout\" { let mut x = 1\n add(x)\n assert x == 2 }",
    );
    let text = lean_emit::emit(&files, &tables, "fixture").unwrap();
    assert!(text.contains(".call"));
    assert!(text.contains(", true, false)"));
    let (files, tables) = checked("test \"float\" { if false { let x: f32 = 1.0 } }");
    assert!(
        lean_emit::emit(&files, &tables, "fixture")
            .unwrap_err()
            .message
            .contains("type outside")
    );
}
#[test]
fn no_tests_are_refused_and_contracts_are_embedded() {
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
            .unwrap()
            .contains("requires := [")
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
fn specification_clauses_retain_checks_labels_and_operand_types() {
    let c = load(
        project()
            .join("corpus/specification_clauses.lsr")
            .to_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(c.errors(), 0);
    let t = c.tables.as_ref().unwrap();
    let deep = lean_emit::emit(&c.files, t, "fixture").unwrap();
    for term in [
        ".whileSpec",
        ".forSpec",
        ".loopAt",
        ".breakTo",
        ".continueTo",
        "decreases := (some",
    ] {
        assert!(deep.contains(term), "{term}");
    }
    let shallow = lean_emit::emit_shallow(&c.files, t, "fixture").unwrap();
    for term in [
        "Shallow.whileChecked",
        "Shallow.forChecked",
        "Shallow.contracted",
        "Shallow.operands",
        ".continueTo",
        ".breakTo",
    ] {
        assert!(shallow.contains(term), "{term}");
    }
    let reports = crate::test_support::reports(&c, None, None);
    assert_eq!(reports.len(), 19);
    for report in &reports {
        let observation = portable(&c, report).unwrap();
        if report.name == "normal exit checks preservation" {
            assert_eq!(
                observation.get("code").and_then(Json::as_str),
                Some("E_INVARIANT_FAILED")
            );
            assert_eq!(
                observation.get("values"),
                Some(&Json::parse("[1,0]").unwrap())
            );
        }
        if report.name == "negative measure" {
            assert_eq!(
                observation.get("code").and_then(Json::as_str),
                Some("E_DECREASES_FAILED")
            );
            assert_eq!(
                observation.get("values"),
                Some(&Json::parse("[-1]").unwrap())
            );
        }
    }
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
fn hidden() { if false { let x: f32 = 1.0 } }
fn middle() { hidden() }
fn ordinary(x: i53) -> i53 { x + 1 }
fn uncalled() { let x: f32 = 2.0 }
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
test "hidden constant path" { { let n: f32 = 1.0
 (n, LIMIT) } }
test "hidden function path" { { let n: f32 = 1.0
 (n, ordinary) } }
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
    assert_eq!(reasons.get("type outside stage 0: Float(F32)"), Some(&4));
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
value type R = { number: f32 }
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
value type R = { number: f32 }
const number: f32 = 1.0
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
        assert_eq!(refusal.message, "type outside stage 0: Float(F32)");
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
        "Shallow.forChecked",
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
        assert!(emitted.contains("Shallow.index ⟨(Shallow.read"));
    }
}

#[test]
fn core_inventory_separates_outside_from_missing_core_and_supported_tests() {
    let (files, tables) = checked(
        r#"
object type Counter = { n: i53 }
fn requires_positive(n: i53) -> i53 requires n > 0 { n }
test "outside" { let c = Counter { n: 1 }; assert c.n == 1 }
test "float core" { assert Number {lexeme: "2.5"}.to_f64() == 2.5 }
test "contract core" { assert requires_positive(1) == 1 }
test "missing core" { trace_value("x") }
"#
        .replace("; ", "\n")
        .as_str(),
    );
    let scan = lean_emit::inventory(&files, &tables);
    assert_eq!(
        (scan.tests, scan.embedded, scan.refused, scan.outside),
        (4, 2, 1, 1),
        "{:?}",
        scan.reasons
    );
    assert_eq!(
        scan.reasons.get("outside semantics: object identity"),
        Some(&1)
    );
}

#[test]
fn portable_ids_are_projected_by_checked_type_and_preserve_record_fields() {
    let source = r#"
value type Data = { id: i53, generation: i53, fields: i53 }
value type Wrapped = { value: Option<Number> }
test "data fields" { assert Data {id: 1, generation: 0, fields: 7} == Data {id: 2, generation: 0, fields: 7} }
test "nested Number" { assert Wrapped {value: Some(Number {lexeme: "1"})} == Wrapped {value: Some(Number {lexeme: "2"})} }
"#;
    let mut sources = laser_core::SourceMap::new();
    sources.add("evidence.lsr", source);
    let inputs = crate::input::Inputs {
        sources,
        in_memory: true,
        paths: vec!["evidence.lsr".into()],
        canonical_paths: vec!["evidence.lsr".into()],
        revision: "fixture".into(),
    };
    let c = Compilation::from_inputs(inputs, true).unwrap();
    assert_eq!(c.errors(), 0);
    let reports = crate::test_support::reports(&c, None, None);
    let a = portable(&c, &reports[0]).unwrap();
    assert_eq!(
        a.get("values").unwrap().as_array().unwrap()[0]
            .get("id")
            .and_then(Json::as_i64),
        Some(1)
    );
    let b = portable(&c, &reports[1]).unwrap();
    let text = b.get("values").unwrap().to_string_compact();
    assert!(text.contains("lexeme"));
    assert!(!text.contains("generation"));
}

#[test]
fn float_evidence_preserves_signed_zero_and_exact_bits() {
    let c = compilation(include_str!(
        "../../../../semantics/corpus/float_evidence.lsr"
    ));
    assert_eq!(c.errors(), 0);
    let mut reports = crate::test_support::reports(&c, None, None);
    assert_eq!(reports.len(), 2);
    for (report, expected) in reports.iter().zip([
        r#"[["9223372036854775808",1],["0",2]]"#,
        r#"[["5008002785635991552","4499096027743125504","4599075939470750516",1],["0","0","0",2]]"#,
    ]) {
        assert_eq!(report.status, "failed");
        assert_eq!(
            portable(&c, report).unwrap().get("values"),
            Some(&Json::parse(expected).unwrap())
        );
    }
    let signed = portable(&c, &reports[0]).unwrap();
    let Some(values) = &mut reports[0].assertion_values else {
        panic!()
    };
    let Json::Array(tuple) = &mut values[0] else {
        panic!()
    };
    tuple[0] = Json::from("0");
    // The actual comparator must reject a model that loses the sign of zero.
    assert_ne!(
        crate::conformance::normalize(&signed),
        crate::conformance::normalize(&portable(&c, &reports[0]).unwrap())
    );
}

#[test]
fn free_close_calls_preserve_the_body_result_and_all_arguments() {
    for (source, status) in [
        (
            include_str!("../../../../semantics/corpus/free_close_failure.lsr"),
            "failed",
        ),
        (
            include_str!("../../../../semantics/corpus/free_close_return.lsr"),
            "passed",
        ),
        (
            "resource G { fn close(own self) }\nimpl G { fn close(own self) {} }\nfn close(own g: G, n: i53) -> i53 { g.close()\n n }\ntest \"args\" { assert close(G {}, 7) == 7 }",
            "passed",
        ),
    ] {
        let (files, tables) = checked(source);
        assert_eq!(
            laser_pilot::run_tests(&files, &tables, None)[0].status,
            status
        );
        let free = files[0].items.iter().find(|item|
            matches!(&item.kind, laser_syntax::ast::ItemKind::Fn(f) if f.name.name == "close")
        ).and_then(|item| tables.res(item.id)).unwrap();
        let laser_sema::Res::Def(free) = free else {
            panic!()
        };
        let text = lean_emit::emit(&files, &tables, "fixture").unwrap();
        assert!(text.contains(&format!("(.call {} [", free.0)), "{text}");
        if source.contains("g.close()") {
            assert!(text.contains("(.close "), "{text}");
        }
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

#[test]
fn old_is_only_a_snapshot_for_checked_contract_nodes() {
    // Actual Pilot/checker verdicts for the reviewer's ordinary function programs:
    // rejected (E_TYPE_MISMATCH), including old() rather than an extractor panic.
    for source in [
        "fn old(n: i53) -> i53 { n + 1 }\ntest \"t\" { assert old(1) == 2 }",
        "fn old() -> i53 { 2 }\ntest \"t\" { assert old() == 2 }",
    ] {
        let c = compilation(source);
        assert!(c.errors() > 0);
        assert!(
            c.check_diags
                .items
                .iter()
                .any(|d| d.code == "E_TYPE_MISMATCH")
        );
        assert_eq!(
            crate::test_support::reports(&c, None, None)[0].status,
            "incomplete"
        );
        let mut bytes = Vec::new();
        assert!(embedding(&c, &mut Output::new(&mut bytes, false)).is_none());
    }
    // Keep resolution authoritative if the checker later permits ordinary old.
    let (mut files, mut tables) =
        checked("fn ordinary(n: i53) -> i53 { n + 1 }\ntest \"t\" { assert ordinary(1) == 2 }");
    let laser_syntax::ast::ItemKind::Test(t) = &mut files[0].items[1].kind else {
        panic!()
    };
    let laser_syntax::ast::StmtKind::Assert { cond, .. } = &mut t.body.stmts[0].kind else {
        panic!()
    };
    let laser_syntax::ast::ExprKind::Binary { lhs: left, .. } = &mut cond.kind else {
        panic!()
    };
    let laser_syntax::ast::ExprKind::Call { callee, .. } = &mut left.kind else {
        panic!()
    };
    let laser_syntax::ast::ExprKind::Path(p) = &mut callee.kind else {
        panic!()
    };
    p.segments[0].name.name = "old".into();
    let text = lean_emit::emit(&files, &tables, "fixture").unwrap();
    assert!(text.contains("(.call ") && !text.contains("(.old "));

    let (files2, tables2) = checked(
        "fn zero() -> i53 { 0 }\nfn f() -> i53 ensures zero() == result { 0 }\ntest \"t\" { f() }",
    );
    files = files2;
    tables = tables2;
    let laser_sema::Res::Def(f) = tables.res(files[0].items[1].id).unwrap() else {
        panic!()
    };
    let laser_syntax::ast::ItemKind::Fn(decl) = &files[0].items[1].kind else {
        panic!()
    };
    let laser_syntax::ast::ExprKind::Binary { lhs: left, .. } = &decl.ensures[0].kind else {
        panic!()
    };
    tables.contracts.get_mut(&f).unwrap().olds.push(left.id);
    assert_eq!(
        lean_emit::emit(&files, &tables, "fixture")
            .unwrap_err()
            .message,
        "invalid checked old operand"
    );
}

#[test]
fn truncated_tuple_record_and_missing_list_type_are_unknown() {
    use laser_sema::Ty;
    let (_, tables) = checked("value type R = { n: i53 }\ntest \"t\" { assert true }");
    let r = laser_sema::DefId(tables.defs.iter().position(|d| d.name == "R").unwrap() as u32);
    let list = laser_sema::DefId(
        tables
            .defs
            .iter()
            .position(|d| d.name == "List" && d.span.is_none())
            .unwrap() as u32,
    );
    let int = Ty::Int(laser_sema::types::IntKind::I53);
    for (ty, value, reason) in [
        (
            Ty::Tuple(vec![int.clone(), int]),
            Json::Null,
            "tuple evidence truncated",
        ),
        (Ty::adt(r, vec![]), Json::Null, "record evidence truncated"),
        (
            Ty::adt(r, vec![]),
            Json::Array(vec![]),
            "record evidence truncated",
        ),
        (
            Ty::adt(list, vec![]),
            Json::Array(vec![]),
            "list element type missing",
        ),
    ] {
        let err = portable_value(
            value,
            &ty,
            &tables,
            &Default::default(),
            &Default::default(),
        )
        .unwrap_err();
        assert!(
            err.contains(reason) && err.contains("comparison unknown"),
            "{err}"
        );
    }
    let c = compilation("test \"tuple\" { assert (1, 0) == (1, 1) }");
    let mut report = crate::test_support::reports(&c, None, None).remove(0);
    assert_eq!(report.status, "failed");
    report.assertion_values = Some(vec![Json::Null, Json::Null]);
    assert!(
        portable(&c, &report)
            .unwrap_err()
            .contains("comparison unknown")
    );
}

#[test]
fn mixed_package_reports_core_refusal_and_retains_outside_inventory() {
    let c = compilation(
        "object type Counter = { n: i53 }\ntest \"outside\" { let c = Counter { n: 1 }\n assert c.n == 1 }\ntest \"core gap\" { trace_value(\"x\") }",
    );
    assert_eq!(c.errors(), 0);
    assert!(
        crate::test_support::reports(&c, None, None)
            .iter()
            .all(|r| r.status == "passed")
    );
    let mut bytes = Vec::new();
    assert!(embedding(&c, &mut Output::new(&mut bytes, false)).is_none());
    let records: Vec<_> = String::from_utf8(bytes)
        .unwrap()
        .lines()
        .map(|s| Json::parse(s).unwrap())
        .collect();
    assert!(records.iter().any(|r| {
        r.get("code").and_then(Json::as_str) == Some("E_UNSUPPORTED")
            && r.get("message")
                .and_then(Json::as_str)
                .unwrap()
                .contains("trace.value")
    }));
    let summary = records
        .iter()
        .find(|r| r.get("kind").and_then(Json::as_str) == Some("lean-refusals"))
        .unwrap();
    assert_eq!(
        summary.get("status").and_then(Json::as_str),
        Some("refused")
    );
    assert_eq!(summary.get("outside").and_then(Json::as_i64), Some(1));
    assert_eq!(summary.get("refused").and_then(Json::as_i64), Some(1));
}

#[test]
fn one_closure_counts_both_core_refusal_and_outside_reasons() {
    let c = compilation(
        "object type Counter = { n: i53 }\ntest \"both\" { let c = Counter { n: 1 }\n trace_value(\"x\") }",
    );
    assert_eq!(c.errors(), 0);
    let reports = crate::test_support::reports(&c, None, None);
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].status, "passed");
    let scan = lean_emit::inventory(&c.files, c.tables.as_ref().unwrap());
    assert_eq!(
        (scan.tests, scan.embedded, scan.refused, scan.outside),
        (1, 0, 1, 1)
    );
    for human in [false, true] {
        let mut bytes = Vec::new();
        assert!(embedding(&c, &mut Output::new(&mut bytes, human)).is_none());
        let output = String::from_utf8(bytes).unwrap();
        let summary = output
            .lines()
            .filter_map(|s| Json::parse(s).ok())
            .find(|r| r.get("kind").and_then(Json::as_str) == Some("lean-refusals"))
            .unwrap();
        assert_eq!(
            summary.get("status").and_then(Json::as_str),
            Some("refused")
        );
        assert_eq!(summary.get("refused").and_then(Json::as_i64), Some(1));
        assert_eq!(summary.get("outside").and_then(Json::as_i64), Some(1));
        assert!(output.contains("E_UNSUPPORTED") && output.contains("trace.value"));
    }
}

#[test]
fn checked_cleanup_order_is_authoritative() {
    let (files, mut tables) = checked(
        "resource G { fn close(own self) }\nimpl G { fn close(own self) {} }\ntest \"order\" { using a = G {}\n using mid = G {}\n using b = G {} }",
    );
    let laser_syntax::ast::ItemKind::Test(t) = &files[0].items[2].kind else {
        panic!()
    };
    let ids: Vec<_> = ["a", "mid", "b"]
        .iter()
        .map(|n| laser_sema::DefId(tables.defs.iter().position(|d| &d.name == n).unwrap() as u32))
        .collect();
    let order = vec![ids[2], ids[1], ids[0]];
    tables.cleanups.insert(t.body.id, order.clone());
    let text = lean_emit::emit(&files, &tables, "fixture").unwrap();
    assert!(
        text.contains(&format!(
            "(.cleanup [{}, {}, {}]",
            order[0].0, order[1].0, order[2].0
        )),
        "{text}"
    );
}

#[test]
fn reviewer_resource_programs_keep_the_actual_checker_verdicts() {
    for (source, code) in [
        (
            include_str!("../../../../semantics/corpus/resource_identity.lsr"),
            "E_MISSING_BOUND",
        ),
        (
            include_str!("../../../../semantics/corpus/resource_closed_evidence.lsr"),
            "E_USE_AFTER_MOVE",
        ),
        (
            include_str!("../../../../semantics/corpus/resource_double_close.lsr"),
            "E_USE_AFTER_MOVE",
        ),
        (
            include_str!("../../../../semantics/corpus/resource_cleanup_order.lsr"),
            "E_RESOURCE_UNCLOSED",
        ),
    ] {
        let c = compilation(source);
        assert!(c.errors() > 0);
        assert!(c.check_diags.items.iter().any(|d| d.code == code));
        assert_eq!(
            crate::test_support::reports(&c, None, None)[0].status,
            "incomplete"
        );
    }
}

#[test]
fn shallow_refuses_slice_four_constructs_and_missing_function_signatures() {
    for source in [
        include_str!("../../../../semantics/corpus/resources.lsr"),
        include_str!("../../../../semantics/corpus/refinements.lsr"),
        include_str!("../../../../semantics/corpus/numeric_surface.lsr"),
    ] {
        let c = compilation(source);
        assert_eq!(c.errors(), 0);
        assert!(lean_emit::emit_shallow(&c.files, c.tables.as_ref().unwrap(), "fixture").is_err());
    }
    let (files, mut tables) = checked("fn f() {}\ntest \"t\" { f() }");
    let laser_sema::Res::Def(d) = tables.res(files[0].items[0].id).unwrap() else {
        panic!()
    };
    tables.fn_sigs.remove(&d);
    assert!(
        lean_emit::emit(&files, &tables, "fixture")
            .unwrap_err()
            .message
            .contains("signature")
    );
    assert!(
        lean_emit::emit_shallow(&files, &tables, "fixture")
            .unwrap_err()
            .message
            .contains("signature")
    );
}

#[test]
fn inline_byte_views_retain_snapshots_and_stored_views_are_refused() {
    let (files, tables) = checked(
        "test \"views\" { let s = \"aé\"\n for b in s.view() { assert b > 0 }\n let bytes = b\"ab\"\n for b in bytes.view() { assert b > 0 } }",
    );
    let deep = lean_emit::emit(&files, &tables, "fixture").unwrap();
    let shallow = lean_emit::emit_shallow(&files, &tables, "fixture").unwrap();
    assert!(deep.contains(".builtin \"string.view\""));
    assert!(deep.contains(".builtin \"bytes.view\""));
    assert!(shallow.contains("Shallow.builtin \"string.view\""));
    assert!(shallow.contains("Shallow.builtin \"bytes.view\""));
    let (files, tables) =
        checked("test \"stored\" { let s = \"a\"\n let v = s.view()\n assert v.len() == 1 }");
    assert!(lean_emit::emit(&files, &tables, "fixture").is_err());
    assert!(lean_emit::emit_shallow(&files, &tables, "fixture").is_err());
}

#[test]
fn reviewer_round2_condition_programs_and_contracts_retain_pilot_results() {
    let source = include_str!("../../../../semantics/corpus/prove_round2.lsr");
    let (files, tables) = checked(source);
    lean_emit::emit(&files, &tables, "round2").unwrap();
    let shallow = lean_emit::emit_shallow(&files, &tables, "round2").unwrap();
    assert!(shallow.contains("Shallow.operands .ge"));
    assert!(shallow.contains("Shallow.predicate (Shallow.bin .or"));
    assert!(shallow.contains("Shallow.contracted"));
    let reports = laser_pilot::run_tests(&files, &tables, None);
    let expected = [
        ("trap", Some("E_OVERFLOW")),
        ("trap", Some("E_INVARIANT_FAILED")),
        ("passed", None),
        ("failed", None),
        ("trap", Some("E_CONTRACT")),
        ("passed", None),
        ("passed", None),
    ];
    assert_eq!(reports.len(), expected.len());
    for (report, (status, code)) in reports.iter().zip(expected) {
        assert_eq!(report.status, status, "{}", report.name);
        if let Some(code) = code {
            let c = compilation(source);
            assert_eq!(
                portable(&c, report)
                    .unwrap()
                    .get("code")
                    .and_then(Json::as_str),
                Some(code),
                "{}",
                report.name
            );
        }
    }
}

#[test]
fn while_condition_self_labels_remain_explicit_checker_refusals() {
    let c = compilation(include_str!(
        "../../../../semantics/corpus/while_condition_labels_refusal.lsr"
    ));
    assert_eq!(c.errors(), 2);
    assert!(
        c.check_diags
            .items
            .iter()
            .filter(|d| d.code == "E_BREAK_OUTSIDE_LOOP")
            .count()
            == 2
    );
}

#[test]
fn reviewer_round3_programs_keep_their_pilot_traps() {
    for (file, count, code, site) in [
        ("a_backedge", 1, "E_OVERFLOW", "n - i - 1"),
        ("b_for", 1, "E_OVERFLOW", "n - i - 1"),
        ("c_call", 1, "E_OVERFLOW", "n - i - 1"),
        ("d_frame", 1, "E_ITER_INVALIDATED", "xs"),
        ("e_promoted", 1, "E_OVERFLOW", "1 - i"),
        ("f_alias", 1, "E_ACCESS_CONFLICT", "xs"),
        ("g_probes", 8, "E_OVERFLOW", "1 - i"),
    ] {
        let c = load(
            project()
                .join("corpus")
                .join(format!("prove_round3_{file}.lsr"))
                .to_str()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(c.errors(), 0, "{file}");
        let t = c.tables.as_ref().unwrap();
        lean_emit::emit(&c.files, t, "round3").unwrap();
        lean_emit::emit_shallow(&c.files, t, "round3").unwrap();
        let reports = laser_pilot::run_tests(&c.files, t, None);
        assert_eq!(reports.len(), count, "{file}");
        for report in reports {
            assert_eq!(report.status, "trap", "{file}/{}", report.name);
            assert_eq!(
                portable(&c, &report)
                    .unwrap()
                    .get("code")
                    .and_then(Json::as_str),
                Some(code),
                "{file}/{}",
                report.name
            );
            let span = report.span.unwrap();
            assert_eq!(
                c.inputs.sources.get(span.file).slice(span),
                site,
                "{file}/{}",
                report.name
            );
        }
    }
}

#[test]
fn proof_promotion_requires_nonempty_equal_differential_observations() {
    let passed = Json::parse(r#"{"name":"test","status":"passed","code":null,"result":{"kind":"unit","value":null},"span":null,"assertion":null,"conjunct":null,"conjuncts":[],"values":[],"resources":[]}"#).unwrap();
    for (observations, equal) in [
        (vec![passed.clone()], true),
        (vec![], false),
        (
            vec![Json::parse(r#"{"name":"test","status":"trap","code":"E_OVERFLOW"}"#).unwrap()],
            false,
        ),
        (
            vec![Json::parse(r#"{"name":"test","status":"invalid","code":"bad model"}"#).unwrap()],
            false,
        ),
        (
            vec![Json::parse(r#"{"name":"test","status":"unknown","code":"budget"}"#).unwrap()],
            false,
        ),
    ] {
        let r = compare_observations(
            "fixture",
            &[passed.clone()],
            &observations,
            Path::new("Model.lean"),
        );
        assert_eq!(agreed(&r), equal, "{r:?}");
        if !equal {
            assert_eq!(r.get("test").and_then(Json::as_str), Some("test"));
        }
    }
    assert!(!agreed(&compare_observations(
        "fixture",
        &[],
        &[],
        Path::new("Model.lean")
    )));
    let invalid = Json::parse(r#"{"name":"test","status":"invalid"}"#).unwrap();
    assert!(!agreed(&compare_observations(
        "fixture",
        &[invalid.clone()],
        &[invalid],
        Path::new("Model.lean")
    )));
}

#[test]
fn reviewer_round4_programs_retain_explicit_pilot_outcomes() {
    for (file, expected) in [
        ("p01_base", vec!["passed"]),
        ("p02_alias_cast", vec!["passed"]),
        ("p03_alias_cast2", vec!["passed"]),
        ("p04_measures", vec!["passed", "passed", "passed"]),
        ("p05_measures2", vec!["passed", "passed", "passed"]),
        (
            "p06_shapes",
            vec!["passed", "E_OVERFLOW", "E_OVERFLOW", "E_INVARIANT_FAILED"],
        ),
        ("p07_alias_quiet", vec!["passed"]),
        ("p08_alias_inout", vec!["E_ACCESS_CONFLICT"]),
        ("p09_index_order", vec!["E_ASSERT_FAILED"]),
        ("p10_shift", vec!["passed"]),
        ("p11_index_trap", vec!["E_INDEX_OUT_OF_RANGE"]),
        ("p12_alias_lit", vec!["passed"]),
    ] {
        let c = load(
            project()
                .join("corpus")
                .join(format!("prove_round4_{file}.lsr"))
                .to_str()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(c.errors(), 0, "{file}");
        let t = c.tables.as_ref().unwrap();
        lean_emit::emit(&c.files, t, "round4").unwrap();
        lean_emit::emit_shallow(&c.files, t, "round4").unwrap();
        let reports = crate::test_support::reports(&c, None, None);
        assert_eq!(reports.len(), expected.len(), "{file}");
        for (report, expected) in reports.iter().zip(expected) {
            let r = portable(&c, report).unwrap();
            let actual = r
                .get("code")
                .and_then(Json::as_str)
                .unwrap_or(&report.status);
            assert_eq!(actual, expected, "{file}/{}", report.name);
            if file == "p09_index_order" {
                assert_eq!(r.get("values"), Some(&Json::parse("[9,2]").unwrap()));
            }
        }
    }
}

#[test]
fn nested_parent_is_checked_before_an_outer_index_can_repair_it() {
    let c = load(
        project()
            .join("corpus/index_parent_order.lsr")
            .to_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(c.errors(), 0);
    let report = crate::test_support::reports(&c, None, None).remove(0);
    assert_eq!(
        portable(&c, &report)
            .unwrap()
            .get("code")
            .and_then(Json::as_str),
        Some("E_INDEX_OUT_OF_RANGE")
    );
    let t = c.tables.as_ref().unwrap();
    lean_emit::emit(&c.files, t, "round4").unwrap();
    lean_emit::emit_shallow(&c.files, t, "round4").unwrap();
}

#[test]
fn observations_distinguish_final_results_trap_sites_and_assertion_sites() {
    let passed = Json::parse(r#"{"kind":"test","name":"same","status":"passed","code":null,"values":[],"resources":[],"result":{"kind":"int","type":"i53","value":"0"},"span":null,"assertion":null,"conjunct":null,"conjuncts":[]}"#).unwrap();
    let check = |a: &Json, b: &Json| {
        compare_observations(
            "fixture",
            &[a.clone()],
            &[b.clone()],
            Path::new("Model.lean"),
        )
    };
    let mut other = passed.clone();
    other.set(
        "result",
        Json::parse(r#"{"kind":"int","type":"i53","value":"1"}"#).unwrap(),
    );
    assert_eq!(
        check(&passed, &other).get("status").and_then(Json::as_str),
        Some("divergent")
    );
    let mut trap = passed.clone();
    trap.set("status", "trap");
    trap.set("result", Json::Null);
    trap.set("code", "E_OVERFLOW");
    trap.set("span", Json::parse("[0,10,20]").unwrap());
    other = trap.clone();
    other.set("span", Json::parse("[0,30,40]").unwrap());
    assert!(!agreed(&check(&trap, &other)));
    trap.set("status", "failed");
    trap.set("code", "E_ASSERT_FAILED");
    trap.set("assertion", Json::parse("[0,10,20]").unwrap());
    other = trap.clone();
    other.set("assertion", Json::parse("[0,30,40]").unwrap());
    assert!(!agreed(&check(&trap, &other)));
    for status in ["unknown", "invalid", "incomplete"] {
        other = passed.clone();
        other.set("status", status);
        assert!(!agreed(&check(&other, &other)));
    }
    let incomplete = Json::parse(r#"{"name":"same","status":"passed"}"#).unwrap();
    assert!(!agreed(&check(&incomplete, &incomplete)));
}

#[test]
fn typed_final_values_preserve_results_and_truncation_is_unknown() {
    let c = compilation(
        "test \"integer\" { 17 }\ntest \"tuple\" { (17, true) }\ntest \"large\" { let mut xs = [0]\n for i in 0..300 { xs.push(i) }\n xs }",
    );
    assert_eq!(c.errors(), 0);
    let reports = crate::test_support::reports(&c, None, None);
    let assertion = compilation(
        "test \"large assertion\" { let mut xs = [0]\n for i in 0..300 { xs.push(i) }\n assert xs == [9] }",
    );
    let report = crate::test_support::reports(&assertion, None, None).remove(0);
    assert!(report.assertion_values.is_none());
    assert!(
        portable(&assertion, &report)
            .unwrap_err()
            .contains("no positional operand evidence")
    );
    let mut incomplete = reports[0].clone();
    incomplete.trace.clear();
    assert!(
        portable(&c, &incomplete)
            .unwrap_err()
            .contains("resource trace incomplete")
    );
    let first = portable(&c, &reports[0]).unwrap();
    assert_eq!(
        first
            .get("result")
            .unwrap()
            .get("value")
            .and_then(Json::as_str),
        Some("17")
    );
    assert_eq!(
        portable(&c, &reports[1])
            .unwrap()
            .get("result")
            .unwrap()
            .get("kind")
            .and_then(Json::as_str),
        Some("tuple")
    );
    assert!(portable(&c, &reports[2]).unwrap_err().contains("truncated"));
}

#[test]
fn projection_probe_exposes_old_range_branch_and_agrees_after_fix() {
    test_prelude();
    let c = load(
        project()
            .join("corpus/projection_ranges.lsr")
            .to_str()
            .unwrap(),
    )
    .unwrap();
    let reports = crate::test_support::reports(&c, None, None);
    let text = lean_emit::emit(&c.files, c.tables.as_ref().unwrap(), &c.inputs.revision).unwrap();
    let dir = project()
        .join(".generated")
        .join(format!("projection-test-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let correct = compare(&c, &text, &reports, &dir.join("Correct.lean")).unwrap();
    assert!(agreed(&correct), "{correct:?}");
    // Retain real sites but force the range-equality branches of the old model.
    let old = text.replace("(.binary .eq (.at", "(.binary .le (.at");
    // For this probe, 0..3 <= 0..5 forces the old model's true branch.
    let changed = compare(&c, &old, &reports, &dir.join("OldBranch.lean")).unwrap();
    assert_eq!(
        changed.get("status").and_then(Json::as_str),
        Some("divergent"),
        "{changed:?}"
    );
    assert_eq!(changed.get("equal").and_then(Json::as_i64), Some(1));
}

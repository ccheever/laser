//! [observed] Draft specification evidence across checking, queries and Pilot.
use crate::{commands::Compilation, session_compile::inputs};
use laser_core::Json;
use std::collections::BTreeMap;

fn checked(source: &str) -> Compilation {
    Compilation::from_inputs(
        inputs(BTreeMap::from([(
            "specification.lsr".into(),
            source.into(),
        )])),
        true,
    )
    .unwrap()
}

#[test]
fn trap_free_claim_is_query_and_test_evidence_without_effect_weakening() {
    let c = checked(
        r#"#[trap_free]
fn increment(n: i53) -> i53 { n + 1 }
test "claim" { assert increment(2) == 3 }
"#,
    );
    assert_eq!(c.errors(), 0, "{:?}", c.check_diags.items);
    let tables = c.tables.as_ref().unwrap();
    let def = *tables.trap_free.iter().next().unwrap();
    assert!(
        tables.fn_sigs[&def]
            .effects
            .contains(laser_sema::types::Effect::Trap)
    );
    let mut symbols = vec![];
    crate::query::symbols(&c.files[0].items, "", &c.inputs.sources, &mut symbols);
    assert_eq!(
        symbols[0]
            .get("claims")
            .and_then(|v| v.get("trap_free"))
            .and_then(Json::as_str),
        Some("asserted")
    );
    let claims = crate::test_support::claims(
        &c,
        crate::test_support::reports(&c, None, None)[0].def,
        false,
    )
    .unwrap();
    assert_eq!(
        claims.as_array().unwrap()[0]
            .get("trap_free")
            .and_then(Json::as_str),
        Some("asserted")
    );
}

#[test]
fn ghost_flag_selects_properties_and_evaluates_auxiliary_assertions() {
    let c = checked(
        r#"fn probe() { ghost let checked = { assert false } }
property "claim" { assert false }
test "ordinary" { probe() }
"#,
    );
    assert_eq!(c.errors(), 0, "{:?}", c.check_diags.items);
    let default = crate::test_support::reports(&c, None, None);
    assert_eq!(default.len(), 1);
    assert_eq!(default[0].status, "passed");
    let enabled = crate::test_support::reports_with_ghost(&c, None, None, true);
    assert_eq!(enabled.len(), 2);
    assert!(enabled.iter().all(|r| r.status == "failed"));
}

#[test]
fn specification_failures_retain_clause_spans_and_contract_operand_evidence() {
    for (body, clause, code) in [
        (
            "while false invariant false { }",
            "invariant false",
            "E_INVARIANT_FAILED",
        ),
        (
            "for i in 0..2 decreases i { }",
            "decreases i",
            "E_DECREASES_FAILED",
        ),
        (
            "while true decreases -1 { }",
            "decreases -1",
            "E_DECREASES_FAILED",
        ),
    ] {
        let c = checked(&format!("test \"clause\" {{ {body} }}"));
        assert_eq!(c.errors(), 0, "{:?}", c.check_diags.items);
        let reports = crate::test_support::reports(&c, None, None);
        let report = &reports[0];
        let span = report.span.unwrap();
        assert_eq!(c.inputs.sources.get(span.file).slice(span), clause);
        assert!(
            report
                .assertion_values
                .as_ref()
                .is_some_and(|v| !v.is_empty())
        );
        assert!(
            report
                .trace
                .iter()
                .any(|r| r.get("code").and_then(Json::as_str) == Some(code)),
            "{:?}",
            report.trace
        );
    }
}

#[test]
fn ghost_initializers_cannot_hide_mutation_or_move_runtime_data() {
    for source in [
        "fn set(inout n: i53) -> i53 { n = 1\n 0 }\nfn probe() { let mut n = 0\n ghost let v = set(n) }",
        "fn probe() { let xs = [1]\n ghost let v = { let moved = xs\n 0 } }",
        "fn probe() -> i53 { ghost let v = 1\n v }",
        "object type Counter = { n: i53 }\nfn write(c: Counter) -> i53 { c.n = 1\n 0 }\nfn probe(c: Counter) { ghost let v = write(c) }",
    ] {
        let c = checked(source);
        assert!(
            c.check_diags
                .items
                .iter()
                .any(|d| d.code == "E_UNSUPPORTED"),
            "{:?}",
            c.check_diags.items
        );
    }
}

#[test]
fn recursive_measure_observes_preconditions_before_descent() {
    let c = checked(
        "fn guarded(n: i53) -> i53 requires n >= 0 decreases n { n }\ntest \"entry\" { guarded(-1) }",
    );
    assert_eq!(c.errors(), 0);
    let reports = crate::test_support::reports(&c, None, None);
    assert!(
        reports[0]
            .trace
            .iter()
            .any(|r| r.get("code").and_then(Json::as_str) == Some("E_CONTRACT"))
    );
    assert!(
        !reports[0]
            .trace
            .iter()
            .any(|r| r.get("code").and_then(Json::as_str) == Some("E_DECREASES_FAILED"))
    );
}

#[test]
fn clause_blocks_inside_closures_keep_their_local_bindings() {
    let c = checked(
        r#"fn bounded(n: i53) -> i53 {
  let count = || {
    let mut i = 0
    while i < n invariant { let bound = n
      i <= bound } decreases n - i { i += 1 }
    for j in 0..2 invariant { let bound = 2
      j < bound } decreases 2 - j { }
    i
  }
  count()
}
test "capture" { assert bounded(3) == 3 }
"#,
    );
    assert_eq!(c.errors(), 0, "{:?}", c.check_diags.items);
    let reports = crate::test_support::reports(&c, None, None);
    assert_eq!(reports[0].status, "passed", "{:?}", reports[0]);
}

#[test]
fn ghost_properties_keep_existing_run_and_test_hole_policies() {
    let c = checked(
        r#"fn unfinished() todo
property "incomplete" { if false { unfinished() } }
fn main(caps: Caps) { }
"#,
    );
    assert_eq!(c.errors(), 0);
    let mut diags = laser_core::diag::Diagnostics::new();
    let enabled =
        laser_pilot::run_main_with_ghost(&c.files, c.tables.as_ref().unwrap(), &mut diags, true);
    // Run checks reached holes dynamically; the test CLI refuses incomplete
    // closures before execution, as it does for ordinary test declarations.
    assert_eq!(enabled.status, "ok");
    let tested = crate::test_support::reports_with_ghost(&c, None, None, true);
    assert_eq!(tested.len(), 1);
    assert_eq!(tested[0].status, "incomplete");
    let default = laser_pilot::run_main(&c.files, c.tables.as_ref().unwrap(), &mut diags);
    assert_eq!(default.status, "ok");
}

#[test]
fn same_named_property_and_test_have_distinct_claim_evidence() {
    let c = checked(include_str!(
        "../../../tests/conformance/specification/same_name_on.lsr"
    ));
    assert_eq!(c.errors(), 0, "{:?}", c.check_diags.items);
    let reports = crate::test_support::reports_with_ghost(&c, None, None, true);
    assert_eq!(reports.len(), 2);
    assert_ne!(reports[0].def, reports[1].def);
    assert!(crate::test_support::claims(&c, reports[0].def, true).is_some());
    assert!(crate::test_support::claims(&c, reports[1].def, true).is_none());
    let ordinary = crate::test_support::reports(&c, None, None);
    assert_eq!(ordinary.len(), 1);
    assert_eq!(ordinary[0].def, reports[1].def);
}

#[test]
fn claims_follow_ghost_edges_only_when_ghost_execution_is_enabled() {
    let c = checked(include_str!(
        "../../../tests/conformance/specification/ghost_claims_off.lsr"
    ));
    assert_eq!(c.errors(), 0, "{:?}", c.check_diags.items);
    let def = crate::test_support::reports(&c, None, None)[0].def;
    assert!(crate::test_support::claims(&c, def, false).is_none());
    let claims = crate::test_support::claims(&c, def, true).unwrap();
    assert_eq!(claims.as_array().unwrap().len(), 1);
    assert_eq!(
        claims.as_array().unwrap()[0]
            .get("item")
            .and_then(Json::as_str),
        Some("helper")
    );

    // Calling the same callee normally as well must retain the runtime edge.
    let mixed = checked(
        "#[trap_free]\nfn helper(n: i53) -> i53 { n }\ntest \"mixed\" { ghost let h = helper(1)\n assert helper(2) == 2 }",
    );
    assert_eq!(mixed.errors(), 0);
    let def = crate::test_support::reports(&mixed, None, None)[0].def;
    assert!(crate::test_support::claims(&mixed, def, false).is_some());
}

use exact_plan::{builder::PlanBuilder, Plan, TypesId};
use exact_plan_observe::{decode, decode_observed, state_schema, OBSERVED_MAX_BYTES};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn bad_root_precedes_empty_input() {
    let p = Plan::default();
    assert!(catch_unwind(AssertUnwindSafe(|| decode(&p, TypesId(0), b""))).is_err());
}

#[test]
fn budget_precedes_bad_root_and_callback() {
    let p = Plan::default();
    let raw = " ".repeat(OBSERVED_MAX_BYTES + 1);
    let mut called = false;
    assert!(decode_observed(&p, TypesId(0), &raw, |_| called = true).is_none());
    assert!(!called);
    assert!(catch_unwind(AssertUnwindSafe(|| {
        decode_observed(&p, TypesId(0), "0", |_| called = true)
    }))
    .is_err());
    assert!(!called);
}

#[test]
fn schema_missing_type_is_not_a_workspace_retry() {
    let mut b = PlanBuilder::default();
    b.slot("bad", TypesId(7), Default::default());
    assert!(catch_unwind(AssertUnwindSafe(|| state_schema(b.plan()))).is_err());
}

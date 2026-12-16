// A supplemental libtest in the linked workspace. The stock test inventory
// stays separate so the two full suites have identical case names.
#[test]
fn reach_dispatch() {
    use crate::events::reach::{admit, enabled, EdgeMargin};
    use exact_plan::{builder::PlanBuilder, ActionsId, BindingKind, BindingsRow, Code, EventKind};
    let value = EdgeMargin::parse("0px 50%").unwrap();
    assert!(value.nonzero());
    assert!(!EdgeMargin::parse("0px 0%").unwrap().nonzero());
    assert!(EdgeMargin::start_only(Some(value)).uniform() == Some(value));
    assert!(EdgeMargin::start_only(None).uniform().is_none());
    assert!(EdgeMargin::default() == EdgeMargin::parse("100%").unwrap());
    let mut plan = PlanBuilder::new(0, 0);
    for kind in [4, 5] {
        plan.node(
            kind,
            None,
            None,
            0,
            &[BindingsRow {
                kind: BindingKind::Prop,
                id: 37,
                expr: Code::default(),
                written: true,
            }],
            &[(EventKind::Reachend, ActionsId(0), &[])],
            None,
        );
    }
    assert!(enabled(plan.plan()));
    assert_eq!(admit(plan.plan(), 0), Ok(()));
    assert_eq!(
        admit(plan.plan(), 1).unwrap_err(),
        "reachend needs list virtualized=true and its keyed rows"
    );
}

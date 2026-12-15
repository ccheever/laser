// Exercise the two public wrappers that the original Cargo tests reach
// only through other entries. Use the unchanged termination test fixtures.
use contract_lower::{termination::Check, Bound, Site};
use exact_plan::ActionsId;

#[test]
fn render_switch_and_admission() {
    for (source, steps, admitted) in [
        (
            include_str!("../../cli/tests/fixtures/termination/literal-over-bound.contract"),
            132_612,
            false,
        ),
        (
            include_str!("../../../diag/fixtures/lower-termination-bound/within/app.contract"),
            12,
            true,
        ),
    ] {
        let file = contract_syntax::parse(source).unwrap();
        let checked = contract_types::check(&file, contract_lower::tags::style).unwrap();
        let analysis = contract_analyze::check(&checked).unwrap();
        let plan = contract_lower::lower(&checked, &analysis, None).unwrap();
        for render in [false, true] {
            let check = Check::with_render_bindings(&plan, render);
            let row = check
                .bounds()
                .iter()
                .find(|row| row.site == Site::Action(ActionsId(0)))
                .unwrap();
            assert_eq!(row.steps, Bound::AtMost(steps));
            assert_eq!(row.holds_for_all_admitted_values(), admitted);
        }
    }
}

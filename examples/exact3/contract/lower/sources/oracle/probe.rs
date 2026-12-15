// Additional calls through the same crate after both unchanged suites.
use contract_lower::{CaptureSites, Profile};

fn plan(input: &str) -> (exact_plan::Plan, contract_lower::Sites) {
    let file = contract_syntax::parse(input).unwrap();
    let checked =
        contract_types::check_all(&file, true, contract_lower::tags::style, None).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    let (plan, sites) = contract_lower::lower_all(
        &checked,
        &analysis,
        None,
        CaptureSites::Publication { omissions: false },
        Profile::Web,
        None,
    )
    .unwrap();
    (plan, sites.unwrap())
}

#[test]
fn timer() {
    let (p, _) = plan(include_str!(
        "../../../explore-engine/tests/ordering/timer.contract"
    ));
    assert_eq!(p.timers.len(), 1);
}

#[test]
fn pages() {
    let (p, _) = plan(FEED);
    assert_eq!(p.resource_pages[0].max_pages, 3);
}

#[test]
fn surfaces() {
    let (_, sites) = plan(include_str!(
        "../../cli/tests/fixtures/surface-signature.contract"
    ));
    let signatures = sites.surface_signatures.unwrap();
    assert_eq!(signatures.len(), 2);
    assert_eq!(signatures.values().map(Vec::len).sum::<usize>(), 5);
}

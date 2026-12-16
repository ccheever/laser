// Test-only sibling of the installed routing methods, run unchanged
// against the stock engine and the instrumented adapter.
use super::*;
use crate::failure_tests::{Host, Op};

// FIXTURES

fn opened(plan: &Plan) -> Host {
    let mut h = Host::new(plan);
    h.engine.open("/").unwrap();
    h.apply(&Op::Present);
    h
}

#[test]
fn split_crossing_uses_the_declared_width() {
    let plan = contract::compile(SPLIT).unwrap();
    let boundary = i32::try_from(plan.route_splits[0].min_width).unwrap() * 64;
    let before = Constraints::new(boundary - 1, 640 * 64);
    let at = Constraints::new(boundary, 640 * 64);
    assert!(!split_thresholds_crossed(&plan, before, before));
    assert!(split_thresholds_crossed(&plan, before, at));
}

#[test]
fn width_class_changes_at_the_compact_limit() {
    let limit = exact_route::ViewportGeometry::COMPACT_MAX_PX as i32 * 64;
    let class = |w| width_class(Constraints::new(w, 640 * 64));
    assert!(matches!(class(limit - 1), exact_route::WidthClass::Compact));
    assert!(matches!(class(limit), exact_route::WidthClass::Regular));
}

#[test]
fn geometry_uses_the_host_width_without_a_fold() {
    let geom =
        viewport_geometry_from_fold(Constraints::new(768 * 64, 640 * 64), &Default::default());
    assert_eq!(geom.width_px, 768);
    assert!(!geom.dual_screen);
}

#[test]
fn outlet_walk_keeps_the_fallback_without_a_back_control() {
    let h = opened(&contract::compile(TYPED).unwrap());
    let session = h.engine.session.as_ref().unwrap();
    assert!(session.reader().len() > 0);
    assert_eq!(outlet_geometry(session, 715), (0, 715, false, false));
}

#[test]
fn a_declared_home_stack_spells_its_location() {
    let plan = contract::compile(TABBED).unwrap();
    let h = opened(&plan);
    let session = h.engine.session.as_ref().unwrap();
    let (routes, value) = session.route().unwrap();
    let router = routes.router(value).unwrap();
    assert_eq!(spelled(&plan, &router).as_deref(), Some("/"));
}

#[test]
fn the_first_tab_owns_the_first_visit() {
    let h = opened(&contract::compile(TABBED).unwrap());
    assert_eq!(h.engine.selected_tab_orders(), Some(0..1));
}

#[test]
fn reset_commits_the_requested_item() {
    let mut h = opened(&contract::compile(TYPED).unwrap());
    assert_eq!(h.engine.replace("/item/27"), Verdict::Accepted);
    // A replacement may not change the root of a one-visit stack.
    assert_eq!(h.engine.url(), "/");
    assert_eq!(h.engine.reset("/item/27"), Verdict::Accepted);
    assert_eq!(h.engine.url(), "/item/27");
}

#[test]
fn a_queued_back_preserves_its_fence() {
    let mut h = opened(&contract::compile(TYPED).unwrap());
    assert_eq!(h.engine.post_back_fenced(Some(77)), Verdict::Queued);
    assert_eq!(h.engine.advance_back_fence_on_pop(), Some(Some(77)));
}

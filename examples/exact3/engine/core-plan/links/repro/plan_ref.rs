// Integration probe for the ownership boundary. Copy into tests/ in
// disposable stock and adapted exact-core-plan workspaces only.
use exact_core_plan::{IntoPlan, PlanRef};
use exact_plan::builder::PlanBuilder;
use std::{rc::Rc, sync::Arc};

#[test]
fn independent_holders_outlive_the_session_handle() {
    let builder = PlanBuilder::new(0, 0);
    let p = builder.plan();
    let owned = p.clone().into_plan();
    let loan = p.into_plan();
    assert_eq!(PlanRef::strong_count(&owned), 1);
    assert!(!std::ptr::eq(&*loan, p));
    let retained = (&owned).into_plan();
    assert!(Arc::ptr_eq(&owned, &retained));
    let mut moved = owned.into_plan();
    assert_eq!(Arc::strong_count(&moved), 2);
    drop(retained);
    let rc = Rc::new((*moved).clone());
    let from_borrow = (&rc).into_plan();
    assert!(!std::ptr::eq(&*from_borrow, &*rc));
    let from_value = rc.into_plan();
    assert!(!Arc::ptr_eq(&from_borrow, &from_value));

    // These operations never enter IntoPlan. The original allocation
    // remains observable after make_mut splits the session's copy.
    let external = Arc::clone(&moved);
    let weak = Arc::downgrade(&external);
    let digest = external.kernel_schema_digest;
    PlanRef::make_mut(&mut moved).kernel_schema_digest ^= 1;
    assert_eq!(external.kernel_schema_digest, digest);
    assert!(!Arc::ptr_eq(&moved, &external));
    drop(moved);
    assert!(weak.upgrade().is_some());
    drop(external);
    assert!(weak.upgrade().is_none());
}

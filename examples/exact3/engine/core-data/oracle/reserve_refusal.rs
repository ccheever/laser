
// The caller has a recoverable allocation error. Refusal must not
// publish a partial live entry. A separate budgeted session checks reuse.
#[test]
#[ignore]
fn cd_control_reserve_refusal() {
    let mut d=Directory::default();
    assert!(matches!(d.try_reserve(1),Err(CoreFault::AllocationRefused)));
    assert!(d.ids().is_empty());
}

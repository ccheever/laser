
#[test]
fn cd_trace_charge_clone() {
    let charges = pages::projection::KeyCharges::default();
    assert_eq!(charges.get(3), None);
    charges.record(9, 70);
    charges.record(3, 17);
    let copy = charges.clone();
    charges.record(3, 5);
    assert_eq!(copy.get(3), Some(17));
    assert_eq!(copy.get(9), Some(70));
    assert_eq!(copy.get(4), None);
    assert_eq!(charges.get(3), Some(5));
}

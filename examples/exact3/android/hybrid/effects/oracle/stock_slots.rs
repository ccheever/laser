// The same operations as the opaque slot control, on Rust's original map.
#[test]
fn ah_carrier_loans() {
    let mut loans = std::collections::BTreeMap::new();
    loans.insert(8, "later");
    loans.insert(7, "earlier");
    loans.retain(|id, _| *id != 7);
    assert!(loans.remove(&7).is_none());
    assert_eq!(loans.remove(&8), Some("later"));
    let Reply::Called(Err(e)) = unavailable() else {
        panic!()
    };
    assert_eq!(e.message, "Android module operation failed");
}

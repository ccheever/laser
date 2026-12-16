#[test]
fn ah_carrier_loans() {
    let mut loans = Loans::default();
    loans.insert(8, "later");
    loans.insert(7, "earlier");
    loans.prune(&[0, 1]);
    assert!(loans.remove(7).is_none());
    assert_eq!(loans.remove(8), Some("later"));
    let Reply::Called(Err(e)) = unavailable() else {
        panic!()
    };
    assert_eq!(e.message, "Android module operation failed");
}

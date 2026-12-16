
#[test]
fn pc_contract_sweep() {
    assert!(!Support::Open.responded());
    assert!(Support::Open.unstruck());
    assert!(Support::Impact.responded());
    assert!(!Support::Impact.unstruck());
    let b = Body::default();
    assert_eq!(super::angular_span(&b, 2., 3., 0.5), 192.);
}

#[test]
fn ah_carrier_loans() {
    let mut calls = LocalCalls::default();
    calls.directory.resize(3, 0);
    assert_eq!(
        k::ah_local_script(&mut calls.directory, 7, true).unwrap(),
        0
    );
    assert_eq!(
        k::ah_local_script(&mut calls.directory, 8, true).unwrap(),
        1
    );
    assert_eq!(
        k::ah_local_script(&mut calls.directory, 7, false).unwrap(),
        0
    );
    assert_eq!(
        k::ah_local_script(&mut calls.directory, 8, false).unwrap(),
        0
    );
    let Reply::Called(Err(e)) = unavailable() else {
        panic!()
    };
    assert_eq!(e.message, "Android module operation failed");
}

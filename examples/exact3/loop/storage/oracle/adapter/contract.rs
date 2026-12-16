#[test]
fn storage_contract() {
    let mut buf = [0; 32000];
    let mut state = [0; 64];
    assert_eq!(lo_storage_capture_row(3, 0, 0, 0, &mut [0; 3]).unwrap(), 2);
    assert_eq!(lo_storage_minimum().unwrap(), 32 << 30);
    assert!(!lo_storage_same_volume(1, 2).unwrap());
    let n = lo_storage_destinations(&mut buf).unwrap();
    assert!(buf[..n as usize].starts_with(b"Cargo target directory\0"));
    let n = lo_storage_message(&state, 80, 0, b"dir", b"", b"failed", &mut buf).unwrap();
    assert_eq!(&buf[..n as usize], b"hourly-log: dir: failed");
    let n = lo_storage_filename(1, b"x/y", &mut buf).unwrap();
    assert_eq!(&buf[..n as usize], b"x%2Fy.log");
    let n = lo_storage_failure_log(b"x", b"p", &mut buf).unwrap();
    assert_eq!(&buf[..n as usize], b"px");
    assert_eq!(
        lo_storage_step(0, 3, &[0; 8], &mut state, &mut buf, &[]).unwrap(),
        2
    );
    assert_eq!(state[4], 30);
}

#[test]
fn storage_contract() {
    let mut buf = [0; 32000];
    let mut state = [0; 64];
    assert_eq!(lo_storage_capture_row(3, 0, 0, 0, &mut [0; 3]).unwrap(), 2);
    assert_eq!(lo_storage_minimum().unwrap(), 32 << 30);
    assert!(!lo_storage_same_volume(1, 2).unwrap());
    let n = lo_storage_route(2, b"root", b"cache", b"target", b"build", &mut buf).unwrap();
    assert_eq!(&buf[..n as usize], b"Cargo target directory\0target");
    let n = lo_storage_debug(0, b"foo", &mut buf).unwrap();
    assert_eq!(&buf[..n as usize], b"\"foo\"");
    let mut event = [0; 64];
    event[0] = 20;
    event[4] = 55;
    event[8] = 1;
    let n = lo_storage_report(&event, b"a", &mut [0; 5], &mut buf).unwrap();
    assert_eq!(&buf[..n as usize], b"7a\0");
    let n = lo_storage_destinations(&mut buf).unwrap();
    assert_eq!(&buf[..n as usize], stock_destinations().as_bytes());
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
    let n = lo_storage_log_name(2, b"abc", &mut buf).unwrap();
    assert_eq!(&buf[..n as usize], b"abc.json");
    let mut plan = [0; 4];
    assert_eq!(
        lo_storage_segments(123, &[], &[], &mut plan, &mut buf).unwrap(),
        0
    );
    assert_eq!(plan, [123, 0, 123, 0]);
    let mut stamp = [0; 6];
    assert_eq!(lo_storage_time(true, 3, 12, &mut stamp).unwrap(), 0);
    assert_eq!((stamp[1], stamp[5]), ((1u64 << 63) - 4, 999999988));
    check_visits();
}

#[cfg(test)]
fn stock_destinations() -> String {
    let mut text = String::from("Cargo target directory\0Cargo build directory\0");
    for name in super::Tier::EVERY.map(super::Tier::records) {
        text.push_str(&format!("{name} record directory\0cache\0{name}\0"));
        text.push_str(&format!(
            "{name} subset record directory\0cache\0{name}-subset\0"
        ));
    }
    text.push_str("receipt directory\0cache\0receipts\0qualification record directory\0cache\0qualifications\0qualification input directory\0cache\0qualification-inputs\0failed qualification directory\0cache\0failed-qualifications\0shared preparation directory\0root\0target/hourly/prebuilt-artifacts\0");
    text
}

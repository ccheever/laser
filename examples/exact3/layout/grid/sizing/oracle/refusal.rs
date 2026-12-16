include!("sizing.rs");

extern "C" {
    fn refuse_growth(flag: i32);
}

fn main() {
    let mut s = host::Session::new(1).unwrap();
    let mut reply = [0; 6];
    let track = [1, 7, 0, 0, 0, 7, 0, 0, 7, 1, 7, 0, 0, 0];
    let mut baseline = [0; 13];
    baseline[0] = 1;
    s.create(0).unwrap();
    assert!(s.init(0, 1, 2, 0, false, 0, 0, 99, false, 0).unwrap());
    for _ in 0..3 {
        assert!(s.step(0, 1, &track, 1, 0, false, false, &mut reply).unwrap());
    }
    assert_eq!(reply[0], 2);
    assert!(s.contribute(0, 0, 1, &baseline).unwrap());
    // Each baseline takes a new row. Exhaust any inline or spare capacity.
    unsafe { refuse_growth(1) };
    assert!((0..1024).any(|_| !s.contribute(0, 0, 1, &baseline).unwrap()));
    unsafe { refuse_growth(0) };
    assert!(!s.contribute(0, 0, 1, &baseline).unwrap());
    assert_eq!(s.need(0, 0, 1).unwrap(), u32::MAX);
    s.destroy(0).unwrap();

    // A positive flex base needs candidate storage during finish.
    // Allocation refusal and checked overflow have distinct sentinels.
    let flex = [1, 0, 0, 0, 5, 0, 1 << 43, 0, 1, 0, 0, 0, 0, 0];
    s.create(0).unwrap();
    for _ in 0..1024 {
        assert!(s.append(0, &flex).unwrap());
    }
    unsafe { refuse_growth(1) };
    let failed = s.finish(0, 0, true, 100, 0, i32::MAX, 0).unwrap();
    unsafe { refuse_growth(0) };
    assert_eq!(failed, i64::MIN);
    s.destroy(0).unwrap();
}

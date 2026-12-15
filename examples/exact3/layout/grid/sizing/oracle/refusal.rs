include!("sizing.rs");

extern "C" {
    fn refuse_growth(flag: i32);
}

fn main() {
    let mut s = host::Session::new(1).unwrap();
    let mut reply = [0; 5];
    let track = [1, 7, 0, 0, 0, 7, 0, 0, 7, 1, 7, 0, 0, 0];
    let mut baseline = [0; 13];
    baseline[0] = 1;
    s.create(0).unwrap();
    assert!(s.init(0, 1, 2, 0, false, 0, 0, 99, false, 0).unwrap());
    for _ in 0..3 {
        assert!(s.step(0, 1, &track, 0, false, false, &mut reply).unwrap());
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
}

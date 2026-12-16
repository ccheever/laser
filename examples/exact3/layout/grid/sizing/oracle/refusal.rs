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
    assert!(!s.wrapping(0).unwrap());
    // A poisoned draft names no row, so the adapter reports the allocation.
    assert!(!s.fault(0, &mut [0; 2]).unwrap());
    s.destroy(0).unwrap();

    // An allocation failure in a step poisons the draft: in the first
    // stage, where a refused line does not, and in a later stage even when
    // the caller marks the step refused.
    // Flexible tracks need candidate storage when the flex fraction is
    // found, after the lines are read.
    let flex = [1, 0, 0, 0, 5, 0, 1 << 43, 0, 1, 0, 0, 0, 0, 0];
    for refused in [false, true] {
        let mut s = host::Session::new(1).unwrap();
        s.create(0).unwrap();
        assert!(s.init(0, 0, 4096, 0, true, 100, 0, i32::MAX, false, 0).unwrap());
        if refused {
            for _ in 0..4096 {
                assert!(s.step(0, 0, &flex, 1, 0, false, false, &mut reply).unwrap());
                assert_eq!(reply[0], 1);
            }
        }
        unsafe { refuse_growth(1) };
        let mut steps = 0;
        loop {
            assert!(s.step(0, 0, &flex, 1, 0, false, refused, &mut reply).unwrap());
            steps += 1;
            if reply[0] != 1 || steps > 100_000 {
                break;
            }
        }
        unsafe { refuse_growth(0) };
        assert_eq!((reply[0], reply[1]), (0, u64::from(u32::MAX)), "{refused}");
        assert!(!s.request_line(0, &mut [0]).unwrap());
        assert!(!s.step(0, 0, &track, 1, 0, false, false, &mut reply).unwrap());
        s.destroy(0).unwrap();
    }

    // A positive flex base needs candidate storage during finish.
    // Allocation refusal and checked overflow have distinct sentinels.
    let flex = [1, 0, 0, 0, 5, 0, 1 << 43, 0, 1, 0, 0, 0, 0, 0];
    // A checked run that fails to allocate is a refusal, not an overflow.
    for checked in [false, true] {
        let mut s = host::Session::new(1).unwrap();
        s.create(0).unwrap();
        assert!(s.check_products(0, checked).unwrap());
        for _ in 0..1024 {
            assert!(s.append(0, &flex).unwrap());
        }
        unsafe { refuse_growth(1) };
        let failed = s.finish(0, 0, true, 100, 0, i32::MAX, 0).unwrap();
        unsafe { refuse_growth(0) };
        assert_eq!(failed, i64::MIN, "{checked}");
        assert_eq!(s.overflow(0).unwrap(), 0);
        s.destroy(0).unwrap();
    }
}

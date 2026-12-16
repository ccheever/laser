include!("sizing.rs");

fn main() {
    let mut s = host::Session::new(1).unwrap();
    let mut reply = [0; 6];
    let track = [0, 7, 0, 0, 0, 7, 0, 0, 7, 1, 7, 0, 0, 0];
    guards(&track);
    overflow();
    readable();
    words();
    let mut cycles = 0;
    for round in 0..96 {
        s.create(0).unwrap();
        assert!(!s.init(0, 0, -1, 0, false, 0, 0, 100, false, 0).unwrap());
        assert!(s.init(0, -2, 0, 1, false, 0, 0, 100, false, 0).unwrap());
        assert!(s.options(0, 0, 0, 0, 0, 0).unwrap());
        assert!(!s
            .step(0, 0, &track[..13], 1, 0, false, false, &mut reply)
            .unwrap());
        assert_eq!(request(&mut s), -2);
        assert!(s.step(0, 0, &track, 1, 0, false, false, &mut reply).unwrap());
        assert_eq!(reply[0], 1);
        assert!(!s.options(0, 0, 0, 0, 0, 0).unwrap());
        assert_eq!(request(&mut s), -1);
        match round % 3 {
            0 => (), // cancel mid-initialization
            1 => {
                // A refused line is requested again and can then succeed.
                assert!(s.step(0, 0, &[], 1, 0, false, true, &mut reply).unwrap());
                assert_eq!(reply[0], 0);
                assert_eq!(request(&mut s), -1);
                assert!(s.step(0, 0, &track, 1, 0, false, false, &mut reply).unwrap());
                assert_eq!(reply[0], 1);
                assert!(!s.request_line(0, &mut [0]).unwrap());
            }
            _ => {
                for _ in 0..32 {
                    assert!(s.step(0, 0, &track, 1, 0, false, false, &mut reply).unwrap());
                    if reply[0] == 3 {
                        break;
                    }
                }
                assert_eq!(reply, [3, 0, 15, 0, 0, 0]);
                assert!(s.step(0, 0, &[], 1, 0, false, false, &mut reply).unwrap());
                assert_eq!(reply, [3, 0, 15, 0, 0, 0]);
                assert_eq!(s.edge(0, -1, true, true).unwrap(), 8);
                assert_eq!(s.edge(0, -1, false, true).unwrap(), 7);
            }
        }
        s.destroy(0).unwrap();
        assert!(s.request_line(0, &mut [0]).is_err());
        cycles += 1;
    }
    println!("{cycles}");
}

fn request(s: &mut host::Session) -> i64 {
    let mut dst = [0];
    assert!(s.request_line(0, &mut dst).unwrap());
    dst[0]
}

fn guards(t: &[u64; 14]) {
    let mut s = host::Session::new(1).unwrap();
    let mut r = [17; 6];
    let mut dst = [17; 3];
    let large = 1u64 << 32;
    s.create(0).unwrap();
    assert!(!s.request_line(0, &mut [0]).unwrap());
    assert!(!s.options(0, 0, 0, 0, 0, 0).unwrap());
    assert!(!s.step(0, 0, t, 1, 0, false, false, &mut r).unwrap());
    assert!(!s.contribute(0, 0, 1, &[0; 13]).unwrap());
    assert!(!s.another(0).unwrap());
    assert_eq!(s.edge(0, 1, true, true).unwrap(), i64::MIN);
    assert!(!s.edges(0, &mut dst).unwrap());
    assert_eq!(s.intrinsic(0, 0, 0).unwrap(), u32::MAX);
    assert_eq!(s.need(0, 0, 0).unwrap(), u32::MAX);
    for (a, b) in [
        (0, -1),
        (i64::MIN, i64::MAX),
        (0, 1i64 << 32),
        (0, 2147483647),
    ] {
        assert!(!s.init(0, a, b, 0, false, 0, 0, 99, false, 0).unwrap());
    }
    assert!(s
        .init(0, -1, 2147483645, 0, false, 0, 0, 99, false, 0)
        .unwrap());
    assert!(!s.init(0, 0, 0, 0, false, 0, 0, 99, false, 0).unwrap());
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    assert!(s
        .init(0, i64::MIN, i64::MIN + 2, 0, false, 0, 0, 99, false, 0)
        .unwrap());
    assert!(!s.append(0, t).unwrap());
    assert_eq!(s.finish(0, 0, false, 0, 0, 99, 0).unwrap(), i64::MIN);
    assert!(!s.request_line(0, &mut []).unwrap());
    assert_eq!(request(&mut s), i64::MIN);
    assert_eq!(s.edge(0, 0, true, true).unwrap(), i64::MAX);
    assert_eq!(s.edge(0, -1, true, true).unwrap(), i64::MIN);
    // Coverage replies other than absent (1) and stored (2) are refused.
    for code in [0, 3, u32::MAX] {
        assert!(!s.step(0, 0, t, code, 0, false, false, &mut r).unwrap());
    }
    assert!(!s.step(0, 0, &[], 1, 0, false, true, &mut r[..5]).unwrap());
    assert_eq!(r, [17; 6]);
    // Rust counts items in usize; every count is accepted.
    assert!(s.step(0, u64::MAX, t, 1, 0, true, false, &mut r).unwrap());
    assert_eq!(request(&mut s), i64::MIN + 1);
    // A provider error takes precedence over a missing track. As in Rust,
    // the state stays readable and the same line is requested again.
    assert!(s.step(0, 0, &[], 1, 0, false, true, &mut r).unwrap());
    assert_eq!(r, [0, 0, 0, 1, 0, 0]);
    assert_eq!(request(&mut s), i64::MIN + 1);
    assert!(s.another(0).unwrap());
    assert!(s.edges(0, &mut dst).unwrap());
    assert_eq!(dst[..2], [0, 7]);
    assert!(s.area(0, 0, 1, &mut dst).unwrap());
    assert!(s.read(0, 0, &mut dst).unwrap());
    assert_eq!(s.edge(0, i64::MIN, true, true).unwrap(), 0);
    assert_eq!(s.need(0, 0, 1).unwrap(), 0);
    assert_eq!(s.intrinsic(0, 0, 1).unwrap(), 0);
    // An allocation failure is the only step failure that poisons the draft;
    // oracle/refusal.rs checks that one.
    dst = [17; 3];
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    assert!(s.init(0, 1, 2, 0, false, 0, 0, 99, false, 0).unwrap());
    assert_eq!(s.edge(0, i64::MIN, true, true).unwrap(), i64::MAX);
    let mut auto = *t;
    auto[0] = 1;
    assert!(s.step(0, 1, &auto, 1, 0, false, false, &mut r).unwrap());
    assert!(!s.contribute(0, 0, 1, &[0; 13]).unwrap());
    assert!(!s.request_line(0, &mut [0]).unwrap());
    assert!(s.step(0, 1, &[], 1, 0, false, false, &mut r).unwrap());
    assert!(s.step(0, 1, &[], 1, 0, false, false, &mut r).unwrap());
    assert_eq!(r[0], 2);
    // Past the rows, the owner names the row Rust indexes: its length and
    // the index, the start first.
    let mut row = [0; 2];
    for (a, b) in [(0, 2), (2, 1), (large, 1), (0, large + 1)] {
        let prefix = [2, if a >= 2 { a } else { b }];
        assert_eq!(s.need(0, a, b).unwrap(), u32::MAX);
        assert!(s.fault(0, &mut row).unwrap());
        assert_eq!(row, prefix);
        row = [0; 2];
        assert_eq!(s.intrinsic(0, a, b).unwrap(), u32::MAX);
        assert!(s.fault(0, &mut row).unwrap());
        assert_eq!(row, prefix);
        assert!(!s.area(0, a, b, &mut dst).unwrap());
        assert!(s.fault(0, &mut row).unwrap());
        assert_eq!(row, [1, if a >= 1 { a } else { b - 1 }]);
        assert!(!s.contribute(0, a, b, &[0; 13]).unwrap());
        assert!(s.fault(0, &mut row).unwrap());
        assert_eq!(row, prefix);
    }
    assert!(!s.fault(0, &mut row[..1]).unwrap());
    assert_eq!(s.need(0, 1, 1).unwrap(), 0);
    assert_eq!(s.intrinsic(0, 1, 1).unwrap(), 0);
    assert!(!s.contribute(0, 0, 1, &[0; 12]).unwrap());
    // Rust files an empty or a reversed span in a length-0 group.
    assert!(s.contribute(0, 1, 0, &[0; 13]).unwrap());
    assert!(s.contribute(0, 0, 0, &[0; 13]).unwrap());
    assert!(s.contribute(0, 0, 1, &[0; 13]).unwrap());
    assert!(!s.edges(0, &mut dst[..1]).unwrap());
    assert!(!s.read(0, 0, &mut dst[..2]).unwrap());
    assert!(!s.read(0, 1, &mut dst).unwrap());
    assert!(!s.read(0, large, &mut dst).unwrap());
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    assert!(!s.append(0, &t[..13]).unwrap());
    assert!(s.append(0, t).unwrap());
    assert!(!s.init(0, 0, 1, 0, false, 0, 0, 99, false, 0).unwrap());
    assert_eq!(s.finish(0, 0, false, 0, 0, 99, 0).unwrap(), 7);
    assert!(!s.area(0, 0, 1, &mut dst[..1]).unwrap());
    assert!(!s.area(0, 1, 1, &mut dst).unwrap());
    assert_eq!(dst, [17; 3]);
    assert!(s.area(0, 0, 1, &mut dst).unwrap());
    assert_eq!(dst, [0, 7, 17]);
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    assert!(s
        .init(0, 10, 12, 3, true, 100, 0, i32::MAX, false, 0)
        .unwrap());
    for _ in 0..32 {
        assert!(s.step(0, 0, t, 1, 0, false, false, &mut r).unwrap());
        if r[0] == 3 {
            break;
        }
    }
    assert_eq!(r[0], 3);
    for line in [i64::MIN, i64::MIN + 9] {
        assert_eq!(s.edge(0, line, true, true).unwrap(), i64::MAX);
        assert_eq!(s.edge(0, line, true, false).unwrap(), 17);
        assert_eq!(s.edge(0, line, false, false).unwrap(), i64::MIN);
    }
    assert_eq!(s.edge(0, i64::MIN + 10, true, false).unwrap(), i64::MIN);
    // Rust answers any pair of track indices, reversed included. An end of
    // zero fails Rust's subtraction first (4); an index past the tracks
    // leaves the reply untouched.
    let (mut first, mut second, mut back) = ([0; 2], [0; 2], [0; 2]);
    assert!(s.area(0, 0, 1, &mut first).unwrap());
    assert!(s.area(0, 1, 2, &mut second).unwrap());
    assert!(s.area(0, 1, 1, &mut back).unwrap());
    assert_eq!(back, [second[0], first[0].wrapping_sub(second[0]).wrapping_add(first[1])]);
    assert!(second[0] > first[0]);
    let mut miss = [9; 2];
    let mut row = [0; 2];
    assert!(!s.area(0, 0, 0, &mut miss).unwrap());
    assert_eq!(miss, [4, 9]);
    assert!(s.fault(0, &mut row).unwrap());
    assert_eq!(row, [2, u64::MAX]);
    miss = [9; 2];
    assert!(!s.area(0, 2, 0, &mut miss).unwrap());
    assert!(s.fault(0, &mut row).unwrap());
    assert_eq!(row, [2, 2]);
    assert!(!s.area(0, 1, 3, &mut miss).unwrap());
    assert!(s.fault(0, &mut row).unwrap());
    assert_eq!(row, [2, 2]);
    assert_eq!(miss, [9; 2]);
    s.destroy(0).unwrap();
}

fn overflow() {
    let mut s = host::Session::new(1).unwrap();
    let t = [
        1,
        0,
        0,
        0,
        5,
        0,
        u64::MAX,
        i64::MAX as u64,
        1,
        0,
        0,
        0,
        0,
        0,
    ];
    // A caller that leaves the mode unset gets release arithmetic.
    s.create(0).unwrap();
    for _ in 0..3 {
        assert!(s.append(0, &t).unwrap());
    }
    assert_eq!(s.finish(0, 0, true, 100, 0, i32::MAX, 0).unwrap(), 100);
    s.destroy(0).unwrap();
    for checked in [true, false] {
        s.create(0).unwrap();
        assert!(s.check_products(0, checked).unwrap());
        for _ in 0..3 {
            assert!(s.append(0, &t).unwrap());
        }
        assert!(!s.check_products(0, !checked).unwrap());
        assert_eq!(
            s.finish(0, 0, true, 100, 0, i32::MAX, 0).unwrap(),
            if checked { i64::MAX } else { 100 }
        );
        // Either way the first overflow is a multiplication.
        assert_eq!(s.overflow(0).unwrap(), 1);
        s.destroy(0).unwrap();
        s.create(0).unwrap();
        assert!(s.check_products(0, checked).unwrap());
        assert!(s
            .init(0, 0, 3, 0, true, 100, 0, i32::MAX, false, 0)
            .unwrap());
        assert!(!s.check_products(0, !checked).unwrap());
        let mut reply = [0; 6];
        for _ in 0..128 {
            assert!(s.step(0, 0, &t, 1, 0, false, false, &mut reply).unwrap());
            if reply[0] != 1 {
                break;
            }
        }
        assert_eq!(reply[0], if checked { 4 } else { 3 });
        assert_eq!(reply[5], 1);
        if checked {
            // A stop leaves the session usable. The same step stops again
            // until the caller switches to wrapping; it then resumes to the
            // release answer.
            assert!(s.step(0, 0, &t, 1, 0, false, false, &mut reply).unwrap());
            assert_eq!((reply[0], reply[5]), (4, 1));
            assert!(s.wrapping(0).unwrap());
            for _ in 0..128 {
                assert!(s.step(0, 0, &t, 1, 0, false, false, &mut reply).unwrap());
                if reply[0] != 1 {
                    break;
                }
            }
            assert_eq!((reply[0], reply[5]), (3, 1));
        }
        for i in 0..3 {
            let mut out = [0; 3];
            assert!(s.read(0, i, &mut out).unwrap());
            assert_eq!(out, [i32::MAX as u64, i * i32::MAX as u64, 1]);
        }
        s.destroy(0).unwrap();
    }
    // The operation numbers are the adapter's: 2 is an addition, here the
    // coverage sum, and 3 a negation, here of an i128::MIN weight.
    s.create(0).unwrap();
    assert!(s.check_products(0, true).unwrap());
    assert!(s.init(0, 0, 2, 0, true, 10, 0, i32::MAX, false, 0).unwrap());
    let mut reply = [0; 6];
    assert!(s.step(0, 0, &t, 2, i64::MAX, false, false, &mut reply).unwrap());
    assert_eq!(reply[0], 1);
    assert!(s.step(0, 0, &t, 2, 1, false, false, &mut reply).unwrap());
    assert_eq!((reply[0], reply[5]), (4, 2));
    assert_eq!(request(&mut s), 1);
    assert!(s.wrapping(0).unwrap());
    assert!(s.step(0, 0, &t, 2, 1, false, false, &mut reply).unwrap());
    assert_eq!(reply[0], 1);
    s.destroy(0).unwrap();
    let min = [1, 0, 0, 0, 5, 0, 0, i64::MIN as u64, 3, 0, 0, 0, 0, 0];
    for checked in [true, false] {
        s.create(0).unwrap();
        assert!(s.check_products(0, checked).unwrap());
        assert!(s.append(0, &min).unwrap());
        assert!(s.append(0, &[1, 0, 0, 0, 5, 0, 1 << 43, 0, 0, 0, 0, 0, 0, 0]).unwrap());
        let inner = s.finish(0, 0, true, 1, 0, i32::MAX, 0).unwrap();
        assert_eq!(inner, if checked { i64::MAX } else { 1 });
        assert_eq!(s.overflow(0).unwrap(), 3);
        s.destroy(0).unwrap();
    }
}

// Step an axis of two auto tracks to its Collect call.
fn collecting(s: &mut host::Session) {
    let auto = [1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    s.create(0).unwrap();
    assert!(s.init(0, 0, 2, 0, true, 100, 0, i32::MAX, false, 0).unwrap());
    let mut r = [0; 6];
    for want in [1, 1, 1, 2] {
        assert!(s.step(0, 2, &auto, 1, 0, false, false, &mut r).unwrap());
        assert_eq!(r[0], want);
    }
    assert_eq!(r[1], 0);
    assert!(s.step(0, 2, &[], 1, 0, false, false, &mut r).unwrap());
    assert_eq!((r[0], r[1]), (2, 1));
}

// Where Rust panics with its state unchanged, or refuses, the session
// stays readable as Rust's state does.
fn readable() {
    let mut s = host::Session::new(1).unwrap();
    let mut r = [0; 6];
    let mut dst = [0; 2];
    // No finish yet: no overflow to name.
    s.create(0).unwrap();
    assert_eq!(s.overflow(0).unwrap(), 0);
    s.destroy(0).unwrap();
    // An empty span at the end line indexes past Rust's tracks (5).
    collecting(&mut s);
    let mut item = [0; 13];
    item[6] = 11;
    assert!(s.contribute(0, 2, 2, &item).unwrap());
    for _ in 0..64 {
        assert!(s.step(0, 2, &[], 1, 0, false, false, &mut r).unwrap());
        if r[0] != 1 {
            break;
        }
    }
    assert_eq!(r[0], 5);
    let mut row = [0; 2];
    assert!(s.fault(0, &mut row).unwrap());
    assert_eq!(row, [2, 2]);
    assert!(s.edges(0, &mut dst).unwrap());
    assert_eq!(dst, [0, 0]);
    assert_eq!(s.need(0, 0, 1).unwrap(), 2);
    s.destroy(0).unwrap();
    // A baseline reads only its start. One at the end line panics in Rust
    // with nothing changed.
    collecting(&mut s);
    let mut baseline = [0; 13];
    baseline[0] = 1;
    baseline[2] = 5;
    assert!(s.contribute(0, 0, u64::MAX, &baseline).unwrap());
    assert!(s.contribute(0, 1, 0, &baseline).unwrap());
    assert!(!s.contribute(0, 2, 3, &baseline).unwrap());
    assert!(s.fault(0, &mut row).unwrap());
    assert_eq!(row, [2, 2]);
    assert_eq!(s.need(0, 0, 1).unwrap(), 2);
    assert!(s.contribute(0, 1, 1, &item).unwrap());
    s.destroy(0).unwrap();
    // A checked stop names only its own step: a refused line after it is a
    // refusal, not a stop.
    s.create(0).unwrap();
    assert!(s.check_products(0, true).unwrap());
    assert!(s.init(0, 0, 2, 0, true, 10, 0, i32::MAX, false, 0).unwrap());
    let t = [0, 7, 0, 0, 0, 7, 0, 0, 7, 1, 7, 0, 0, 0];
    assert!(s.step(0, 0, &t, 2, i64::MAX, false, false, &mut r).unwrap());
    assert!(s.step(0, 0, &t, 2, 1, false, false, &mut r).unwrap());
    assert_eq!((r[0], r[5]), (4, 2));
    assert!(s.step(0, 0, &[], 1, 0, false, true, &mut r).unwrap());
    assert_eq!((r[0], r[1], r[5]), (0, 0, 0));
    assert_eq!(request(&mut s), 1);
    s.destroy(0).unwrap();
}

// Each of the six readable track words lands in its own field. Distinct
// values make a swapped decode index visible.
fn words() {
    let mut s = host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let t = [4, 9, 0, 0, 5, 0, 1 << 43, 0, 21, 5, 40, 33, 6, 7];
    assert!(s.append(0, &t).unwrap());
    let mut dst = [0; 6];
    assert!(s.read(0, 0, &mut dst).unwrap());
    assert_eq!(dst, [21, 33, 7, 5, 40, 6]);
    let mut short = [0; 5];
    assert!(s.read(0, 0, &mut short).unwrap());
    assert_eq!(short, [21, 33, 7, 0, 0]);
    s.destroy(0).unwrap();
}

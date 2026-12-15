include!(concat!(env!("CC_WORK"), "/abi/library.rs"));
fn main() {
    history();
    let values = [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.0,
        -0.0,
        1.0,
        -2.0,
    ];
    let mut compared = 0;
    for x in values {
        for y in values {
            let ratio = cc_ratio(x, y).unwrap();
            let diff = cc_calibration_value(0, 0., 0., x, y, 0).unwrap();
            for (got, want) in [(ratio, y / x), (diff, x - y)] {
                if want.is_nan() {
                    assert!(got.is_nan(), "expected NaN for {x:?}, {y:?}, got {got:?}");
                } else {
                    assert_eq!(got.to_bits(), want.to_bits(), "operands {x:?}, {y:?}");
                }
                compared += 1;
            }
        }
    }
    println!("floating result comparisons {compared}");
    let mut errors = 0;
    for s in [
        "{\u{a0}a: 1, b:\u{a0}2}",
        "{\u{2003}x\u{3000}: \u{2003}42\u{3000}}",
    ] {
        let mut d = [0; 6];
        let count = cc_counter(s.as_bytes(), &mut d).unwrap() as usize;
        let got: Vec<_> = d[..count * 3]
            .chunks_exact(3)
            .map(|p| (&s[p[0] as usize..(p[0] + p[1]) as usize], p[2]))
            .collect();
        let want: Vec<_> = s
            .split(['{', '}', ','])
            .filter_map(|field| {
                let (key, v) = field.split_once(':')?;
                Some((key.trim(), v.trim().parse::<u64>().ok()?))
            })
            .collect();
        if got != want {
            eprintln!("counter {s:?} {got:?} expected {want:?}");
            errors += 1
        }
    }
    for (before, after) in [(u64::MAX, i64::MAX as u64), (i64::MIN as u64, 0)] {
        let got = cc_delta(b"a", before, after);
        let want = std::hint::black_box(after as i64) - std::hint::black_box(before as i64);
        if got.as_ref().ok() != Some(&want) {
            eprintln!("delta {before} {after} {got:?} expected {want}");
            errors += 1
        }
    }
    for k in [[0, 0], [0, 1], [4, 4]] {
        let mut dst = [0; 14];
        let got = cc_reading(&k, &[u64::MAX, 1], &mut dst);
        if got.is_err() || dst[7] != 0 || dst[k[0] as usize] != if k[1] == 1 { u64::MAX } else { 0 }
        {
            eprintln!("sum {k:?} {got:?}");
            errors += 1;
        }
    }
    let max = std::hint::black_box(u64::MAX);
    let width = std::hint::black_box(i32::MAX);
    let captured = cc_capture(1, true, max, 1);
    let widened = cc_dirty(true, true, true, width);
    if captured.as_ref().ok() != Some(&(max + 1)) || widened.as_ref().ok() != Some(&(width + 64)) {
        eprintln!("layout capture {captured:?}, dirty width {widened:?}");
        errors += 1;
    }
    assert!(matches!(
        cc_capture_mode(true, 1, true, max, 1),
        Err(LaserError::OverflowTrap)
    ));
    assert!(matches!(
        cc_dirty_mode(true, true, true, true, width),
        Err(LaserError::OverflowTrap)
    ));
    assert_eq!(errors, 0);
    let mut count = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        assert_eq!(
            base_whitespace(c as u32).unwrap(),
            c.is_whitespace(),
            "{c:?}"
        );
        count += 1;
    }
    println!("Unicode whitespace scalars {count}");
}

fn history() {
    let (mut map, mut log) = (Vec::new(), Vec::new());
    let mut rebuilds = 0;
    for raw in (1u32..=4096).chain(1..=4096) {
        let used = log.len();
        let size = cc_capacity(map.len() as u32, used as u32, 1).unwrap() as usize;
        let fresh = map.len() != size;
        rebuilds += usize::from(fresh);
        map.resize(size, 0);
        log.push(0);
        let mut order = [0];
        let r = cc_walk(
            fresh,
            &[raw],
            &[raw, 0, 0],
            &[],
            used as u32,
            &mut log,
            &mut map,
            &mut [0; 4],
            &mut [0],
            &mut order,
        )
        .unwrap();
        assert_eq!(r as u32, 1);
        assert_eq!(order[0], raw);
        log.truncate((r >> 32) as usize);
        assert_eq!(
            base_map64(&mut map, raw as u64, 0, 0).unwrap(),
            0x100000000 | raw as u64
        );
    }
    assert_eq!(log.len(), 4096);
    assert!(rebuilds <= 15);
    println!(
        "single-node frames {} historical ids {} map rebuilds {rebuilds}",
        2 * log.len(),
        log.len()
    );
}

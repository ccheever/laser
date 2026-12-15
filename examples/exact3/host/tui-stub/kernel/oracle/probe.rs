fn number(op: u16, x: f64, y: f64, z: f64, right: bool) {
    let args = [x, y, z].map(JsValue::from_f64);
    let result = dispatch_ibx_prelude(&mut (), JsValue::UNDEFINED, &args, op);
    let (rc, want) = match result {
        Ok(JsValue(Some(f))) => (0, f),
        Ok(JsValue(None)) => (8, 0.0),
        Err(e) => (e.as_f64().unwrap() as u32 + if right { 16 } else { 0 }, 0.0),
    };
    #[cfg(linked)]
    {
        let mut dst = [0.0];
        let got = ffi::tui_kernel_numeric(op.into(), x, y, z, &mut dst).unwrap();
        assert_eq!(got, rc, "{op}: {x} {y}");
        if want.is_nan() {
            assert!(dst[0].is_nan())
        } else {
            assert_eq!(dst[0].to_bits(), want.to_bits(), "{op}: {x} {y}")
        }
    }
    println!(
        "\tif not tui_kernel_n(op: {op},x: {},y: {},z: {},rc: {rc},want: {},nan: {}): return false",
        x.to_bits(),
        y.to_bits(),
        z.to_bits(),
        want.to_bits(),
        want.is_nan()
    );
}
fn main() {
    for op in 0..=22 {
        println!("pub fn test_tui_kernel_n_{op}() -> bool:");
        let mut inputs = vec![
            -7.75,
            -1.,
            -0.,
            0.,
            1.,
            7.75,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
        ];
        if matches!(op,1..=3|6..=11) {
            for limit in [
                128.,
                256.,
                32768.,
                65536.,
                2147483648.,
                4294967296.,
                9007199254740992.,
            ] {
                inputs.extend([
                    -limit - 1.,
                    -limit - 0.5,
                    -limit,
                    limit - 1.,
                    limit - 0.5,
                    limit,
                ]);
            }
        }
        for x in inputs {
            number(op, x, 3., 5., false)
        }
        if (12..=21).contains(&op) {
            for y in [
                0.,
                -0.,
                -1.,
                1.,
                1.5,
                5.,
                f64::INFINITY,
                9007199254740992.,
                -2147483649.,
            ] {
                let right = (12..=17).contains(&op)
                    && (!y.is_finite()
                        || y >= 9007199254740992.
                        || (op <= 15 && y < -2147483648.)
                        || (matches!(op, 14 | 15) && y < 0.));
                number(op, 7., y, 5., right);
            }
            number(op, -2147483648., -1., 1., false);
            number(op, -0., 0., -0., false);
        }
        println!("\treturn true");
    }
    println!("pub fn test_tui_kernel_sizes() -> bool:");
    for needed in [0, 63, 64, 65, 255, 256, 257, 511, 512, 513, 8193] {
        for cap in [63, 64, 256, 512, 8192] {
            for live in [true, false] {
                let (rc, want) = buffer(needed, cap, live);
                #[cfg(linked)]
                {
                    let mut dst = [0];
                    let got =
                        ffi::tui_kernel_buffer(needed as u64, cap as u64, live, &mut dst).unwrap();
                    assert_eq!((got, dst[0]), (rc, want as u64));
                }
                println!(
                    "\tif not tui_kernel_size(need: {needed},cap: {cap},live: {live},rc: {rc},want: {want}): return false"
                );
            }
        }
    }
    println!("\treturn true");
    for id in 0..2 {
        let wakes = std::rc::Rc::new(AtomicU64::default());
        let w = wakes.clone();
        let a = Actor {
            metrics: Metrics,
            tripped: AtomicBool::default(),
            fault_pending: AtomicBool::default(),
            slow_streak: AtomicU32::default(),
            wake: Box::new(move || {
                w.fetch_add(1, Ordering::Relaxed);
            }),
        };
        let mut s = [0u64; 4];
        println!(
            "pub fn test_tui_kernel_frames_{id}() -> bool:\n\tvar s: FixedArray[u64, 4]=fixed_new()"
        );
        for (op, t) in [
            (2, 0),
            (0, 80001),
            (0, 80000),
            (0, 80001),
            (id, 80001),
            (0, 80001),
            (0, 80001),
            (0, 80001),
            (1, 3),
            (2, 0),
            (2, 0),
            (0, 0),
        ] {
            let rc = if op == 2 {
                u32::from(a.fault_pending.swap(false, Ordering::AcqRel))
            } else {
                match a.finish(t, if op == 1 { Err("error".into()) } else { Ok(0) }) {
                    Ok(_) => 0,
                    Err(s) if s == "error" => 1,
                    Err(s) if s.contains("auto-disabled") => 2,
                    Err(s) if s == "kernel circuit breaker tripped" => 3,
                    Err(e) => panic!("{e}"),
                }
            };
            let streak = a.slow_streak.load(Ordering::Relaxed) as u64;
            let tripped = a.tripped.load(Ordering::Relaxed) as u64;
            let pending = a.fault_pending.load(Ordering::Relaxed) as u64;
            let n = wakes.load(Ordering::Relaxed);
            #[cfg(linked)]
            {
                assert_eq!(ffi::tui_kernel_finish(&mut s, op, t).unwrap(), rc);
                assert_eq!(s, [streak, tripped, pending, n]);
            }
            println!(
                "\tif not tui_kernel_frame(edit s: s.as_mut_slice(),op: {op},t: {t},rc: {rc},streak: {streak},tripped: {tripped},pending: {pending},wakes: {n}): return false"
            );
        }
        println!("\treturn true");
    }
}

#[test]
fn ao_samples() {
    let max = MAX_CLOCK_MS;
    let mut samples = vec![
        (0., 0.),
        (-0., -0.),
        (0., 300.),
        (1000., 0.),
        (max - 1., 2.),
        (max, 0.),
        (max, 1.),
        (1., -2.),
        (0., f64::INFINITY),
        (f64::NEG_INFINITY, 0.),
        (0., f64::NAN),
    ];
    let mut state = 73u32;
    for _ in 0..32 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        samples.push((f64::from(state) / 8., f64::from(state as i32) / 4.));
    }
    for (offset, elapsed) in samples {
        let word = boot_clock(offset, elapsed)
            .map(f64::to_bits)
            .unwrap_or(u64::MAX);
        println!("AO boot {} {} {word}", offset.to_bits(), elapsed.to_bits());
    }
}

#[test]
fn ao_samples_wall() {
    use std::time::Duration;
    for readings in [
        [
            f64::NAN,
            1.,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
        ],
        [
            0., 80., 80., 80., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0.,
        ],
        [
            2., 3., 3., 4., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0.,
        ],
        [
            8., 7., 1., 2., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0., 0.,
        ],
        [
            0., 9., 1., 5., 4., 6., 8., 10., 6., 9., 0., 3., 0., 3., 0., 5.,
        ],
        [
            0., 9., 1., 9., 4., 11., 8., 14., 6., 11., 0., 4., 0., 3., 5., 7.,
        ],
        [
            0., 9., 1., 9., 4., 11., 8., 14., 6., 11., 0., 4., 0., 3., 5., 6.,
        ],
        [
            0.,
            f64::NAN,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
            0.,
        ],
    ] {
        let mut times = readings.into_iter();
        let mut calls = 0;
        let (date, mid) = bracket_wall(&mut || times.next().unwrap(), &mut || {
            let date = UNIX_EPOCH + Duration::from_secs(calls);
            calls += 1;
            date
        });
        print!(
            "AO bracket {calls} {} {}",
            date.duration_since(UNIX_EPOCH).unwrap().as_secs(),
            if mid.is_nan() {
                f64::NAN.to_bits()
            } else {
                mid.to_bits()
            }
        );
        for t in readings {
            print!(" {}", t.to_bits());
        }
        println!();
    }
    for (s, ms) in [(10., 80.), (10.08, 80.), (0., 0.), (1.5, 1000.)] {
        let date = UNIX_EPOCH + Duration::from_secs_f64(s);
        let w = wall_time(date, ms).unwrap();
        println!(
            "AO wall {} {} {}",
            s.to_bits(),
            ms.to_bits(),
            w.epoch_at_zero.to_bits()
        );
        println!("AO zone 7200 {}", w.utc_offset.to_bits());
    }
}

#[test]
fn ao_samples_errors() {
    for value in [
        -1.,
        MAX_CLOCK_MS + 1.,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        -f64::from_bits(1),
    ] {
        let err = boot_clock(value, 0.).unwrap_err();
        println!(
            "AO diagnostic 1 {} - - {}",
            value.to_bits(),
            crate::hex(err.as_bytes())
        );
    }
    let date = UNIX_EPOCH - std::time::Duration::from_secs(1);
    let detail = date.duration_since(UNIX_EPOCH).unwrap_err().to_string();
    let err = wall_time(date, 0.).err().unwrap();
    println!(
        "AO diagnostic 2 0 {} - {}",
        crate::hex(detail.as_bytes()),
        crate::hex(err.as_bytes())
    );
    let unavailable = utc_offset(u64::MAX).unwrap_err();
    println!(
        "AO diagnostic 3 0 - - {}",
        crate::hex(unavailable.as_bytes())
    );
}

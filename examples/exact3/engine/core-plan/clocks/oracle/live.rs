#[test]
fn cp_clock_live_vectors() {
    fn hex(s: &str) -> String {
        if s.is_empty() {
            return "-".into();
        }
        s.bytes().map(|b| format!("{b:02x}")).collect()
    }
    let mut cases = vec![
        (0., -9223372036854775808000., 0., "timer"),
        (-62135596800000., 0., -600000., "date-long"),
        (0., 0., -1e-15, "time-short"),
        (0., 0., -1e-15, "time-medium"),
        (0., 0., 0., "invalid"),
        (0., -1., 0., "relative-reservation"),
        (0., 1., 0., "relative-reservation"),
        (f64::NAN, 1., 0., "timer"),
        (f64::INFINITY, 0., 1., "countdown"),
    ];
    for fmt in FORMATS {
        for dt in [
            -62135596800001.,
            -62135596800000.,
            -1.,
            0.,
            1.,
            253402300799999.,
            253402300800000.,
        ] {
            cases.push((dt, 0., 0., *fmt));
        }
    }
    for m in [
        0., 1., 59., 60., 90., 1439., 1440., 2160., 43199., 43200., 525599., 525600., 788400.,
    ] {
        for sign in [-1., 1.] {
            cases.push((m * sign * 60000., 0., 0., "relative"));
        }
    }
    for dt in [
        999., 1000., 3599000., 3599001., 3600000., 35999999., 36000000., 36000001.,
    ] {
        for fmt in ["countdown", "timer"] {
            cases.push((dt, 0., 0., fmt))
        }
    }
    let mut seed = 41u64;
    for i in 0..27 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        cases.push((
            (seed % 300000000000000) as f64 - 60000000000000.25,
            28.5,
            (i as f64 - 13.) * 30.,
            FORMATS[i % 9],
        ));
    }
    for (dt, now, off, fmt) in cases {
        let r = TimeRequest {
            datetime: dt,
            now,
            format: fmt,
            locale: "en-US",
            time_zone: "UTC",
            utc_offset: off,
        };
        let shown = english(&r).unwrap_or_default();
        let width = reservation(&r);
        let delay = if fmt == "relative" {
            relative_delay(dt, now).to_bits()
        } else {
            0
        };
        println!(
            "CLOCK format {} {} {} {fmt} {} {} {delay} {}",
            dt.to_bits(),
            now.to_bits(),
            off.to_bits(),
            hex(&shown),
            hex(&width),
            u8::from(instant(dt))
        );
    }
}

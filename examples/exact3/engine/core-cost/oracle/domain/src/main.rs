include!(concat!(env!("CC_WORK"), "/abi/library.rs"));
#[link(name = "ccost", kind = "static")]
unsafe extern "C" {}

fn main() {
    // All possible powf and log10 arguments in judge::growths.
    let mut differences = [0; 2];
    let mut max_ulp = [0; 2];
    let mut pairs = 0;
    for i in 1..4 {
        let a = cc_base(2, i).unwrap();
        let ratio = cc_size(i).unwrap() as f64 / cc_size(a).unwrap() as f64;
        let exponent = libm::log10(ratio);
        let bound = libm::pow(12., exponent);
        assert_eq!(bound.to_bits(), cc_bound(2).unwrap().to_bits());
        let platform = ratio.log10();
        for (j, (x, y)) in [(platform, exponent), (12f64.powf(platform), bound)]
            .into_iter()
            .enumerate()
        {
            let ulp = x.to_bits().abs_diff(y.to_bits());
            differences[j] += usize::from(ulp != 0);
            max_ulp[j] = max_ulp[j].max(ulp);
        }
        pairs += 1;
    }
    println!("bulk intervals {pairs} vs libm. Platform differences and max ULP for log10 and powf {differences:?} {max_ulp:?}");

    let schedules: Vec<_> = include_str!("../../trace.txt")
        .lines()
        .map(|s| s.split_once(' ').unwrap())
        .collect();
    let phases = [
        "layout",
        "take",
        "layout+scene",
        "acknowledge",
        "blocked-publication",
        "apply",
        "press",
        "",
    ];
    let mut seed = 0xba54bfa1u64;
    let (mut count, mut refused) = (0, 0);
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let vary = |s: &str| {
            let mut v = s.as_bytes().to_vec();
            match i % 7 {
                0 => v.clear(),
                1 => v.truncate((seed >> 32) as usize % (v.len() + 1)),
                2 => v.push((seed >> 56) as u8),
                3 => v.extend_from_slice("💡\n".as_bytes()),
                4 => v.resize(512, 0),
                _ => {}
            }
            v
        };
        let name = vary(schedules[seed as usize % schedules.len()].0);
        let expected = schedules
            .iter()
            .find(|p| p.0.as_bytes() == name)
            .map(|p| p.1.as_bytes());
        let mut v = [0; 16];
        let n = cc_schedule(&name, &mut v).unwrap();
        assert_eq!(
            expected,
            (n != u32::MAX).then(|| &v[..n as usize]),
            "schedule {i} {name:?}"
        );
        refused += usize::from(expected.is_none());
        let label = vary(phases[(seed >> 32) as usize % phases.len()]);
        let kind = match std::str::from_utf8(&label) {
            Err(_) => u32::MAX,
            Ok("layout") => 1,
            Ok("take" | "layout+scene") => 2,
            Ok("acknowledge") => 3,
            Ok("blocked-publication") => 4,
            Ok("apply") => 5,
            _ => 0,
        };
        assert_eq!(kind, cc_phase(&label).unwrap(), "phase {i} {label:?}");
        let arg = vary("baseline");
        let mut state = [CCLaunch::default()];
        let mut dst = [0; 128];
        assert_eq!(
            cc_launch_core(b"", true, 0, 0, &mut state, &mut dst).unwrap(),
            1
        );
        let parsed = std::str::from_utf8(&arg);
        let cmd = cc_launch_core(&arg, parsed.is_ok(), 0, 0, &mut state, &mut dst).unwrap();
        assert_eq!(
            cmd,
            match parsed {
                Ok("baseline") => 0,
                Ok(_) => 2,
                Err(_) => u32::MAX,
            },
            "launch {i} {arg:?}"
        );
        if cmd == 2 {
            assert_eq!(state[0].entry, 1);
            let ns = seed.rotate_left(17);
            assert_eq!(
                cc_launch_core(&arg, true, seed, ns, &mut state, &mut dst).unwrap(),
                3
            );
            let want = format!(r#"{{"engine_instructions":{seed},"main_to_frame_ns":{ns}}}"#);
            assert_eq!(&dst[..state[0].bytes as usize], want.as_bytes());
            assert_eq!(
                cc_launch_core(&arg, true, seed, ns, &mut state, &mut dst).unwrap(),
                4
            );
            assert_eq!(
                cc_launch_core(&arg, true, seed, ns, &mut state, &mut dst).unwrap(),
                0
            );
        }
        if let Ok(s) = std::str::from_utf8(&arg) {
            assert_eq!(
                s != "baseline",
                cc_launch(&arg).unwrap(),
                "launch {i} {arg:?}"
            );
        } else {
            // Rust's args() rejects invalid UTF-8 before the launch call.
            assert_eq!(cc_launch_request(1, &arg, false).unwrap(), u32::MAX);
        }
        count += 1;
    }
    println!("generated schedule names, phase labels and launch arguments {count} each. Schedule refusals {refused}");
}

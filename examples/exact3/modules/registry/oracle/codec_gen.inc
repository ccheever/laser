fn codec_run() {
    let samples = samples();
    let mut seed = 17u32;
    let mut accepted = 0;
    let mut invalid = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let (kind, src) = &samples[(seed >> 8) as usize % samples.len()];
        let mut s = src.clone();
        let at = seed as usize % s.len();
        match i % 8 {
            0 => s[at] = (seed >> 24) as u8,
            1 => s.truncate(at),
            2 => s.insert(at, b'\n'),
            3 => s.insert(at, 0xff),
            4 => s
                .splice(at..at + 1, format!("{seed}").bytes())
                .for_each(drop),
            5 => s.push(b' '),
            6 => s.insert(at, (seed >> 27) as u8),
            _ => (),
        }
        let mut work = [0; 4096];
        let mut dst = [0; 4096];
        let mut text = [0; 4096];
        let n = k::mr_decode(*kind, &s, &mut work, &mut dst).unwrap();
        if let Some((wire, canonical)) = codec_oracle(*kind, &s) {
            assert_eq!(n, wire.len() as i64, "decode {kind} {s:?}");
            assert_eq!(wire, &dst[..n as usize], "{kind} {s:?}");
            let size = k::mr_encode(*kind, &wire, &mut text).unwrap();
            assert_eq!(size, canonical.len() as i64, "encode {kind} {s:?}");
            assert_eq!(canonical, &text[..size as usize], "{kind} {s:?}");
            accepted += 1;
        } else {
            assert_eq!(n, -2, "decode {kind} {s:?}");
            assert_eq!(
                k::mr_encode(*kind, &s, &mut text).unwrap(),
                -2,
                "bad loan {kind} {s:?}"
            );
            invalid += 1;
        }
    }
    println!(
        "{}",
        serde_json::json!({"decoded_and_encoded":accepted,"invalid_json_and_loans":invalid})
    );
}

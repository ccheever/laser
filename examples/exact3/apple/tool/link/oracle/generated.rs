include!("abi/link.rs");

// Exercise the integer grammar with the same two FromStr calls as Settings.
// The full serde visitor and error strings have separate crate vectors.
fn choose(v: &str) -> Result<&'static str, std::num::ParseIntError> {
    let mut it = v.split('.');
    let major = it.next().unwrap_or_default().parse::<u32>()?;
    let minor = it.next().unwrap_or("0").parse::<u32>()?;
    Ok(if (major, minor) >= (27, 1) {
        "apple/swift/FoldHinge.swift"
    } else {
        "apple/swift/FoldContinuous.swift"
    })
}
fn main() {
    let mut seed = 0x73858a32u32;
    let mut count = 0;
    let mut scratch = [0; 192];
    let mut status = [0];
    let mut dst = [0; 192];
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let major = match seed & 7 {
            0 => "27".to_string(),
            1 => "+28".to_string(),
            2 => "".to_string(),
            3 => format!("{seed}0"),
            4 => "026".to_string(),
            5 => "27x".to_string(),
            _ => seed.to_string(),
        };
        let minor = match (seed >> 5) & 7 {
            0 => "".to_string(),
            1 => "0".to_string(),
            2 => "1".to_string(),
            3 => "+01".to_string(),
            4 => format!("{seed}000"),
            5 => "x".to_string(),
            _ => format!("{}", seed % 255),
        };
        let version = match i % 3 {
            0 => major,
            1 => format!("{major}.{minor}"),
            _ => format!("{major}.{minor}.ignored{seed}"),
        };
        let data = format!("{{\"other\":[null,{{\"n\":{seed}}}],\"Version\":\"{version}\"}}");
        let n = at_fold_sdk_source(data.as_bytes(), &mut scratch, &mut status, &mut dst).unwrap();
        assert!(n > 0);
        let answer = choose(&version);
        assert_eq!(answer.is_ok(), matches!(status[0], 1 | 2), "{version}");
        let expected = answer.map(str::to_owned).unwrap_or_else(|e| e.to_string());
        assert_eq!(&dst[..n as usize], expected.as_bytes(), "{version}");
        count += 1;
    }
    println!("{count}");
}

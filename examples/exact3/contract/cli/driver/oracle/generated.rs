mod k {
    include!(concat!(env!("TMPDIR"), "/abi/driver.rs"));
}

fn main() {
    let pieces = [
        "",
        " warning [",
        "] ",
        "lower-symbol-platform",
        " ships web (a), where it is blank",
        " blank on web too",
        " ships ",
        "a) and b",
        ", where it is blank",
        "é",
        "\n",
        "🌀",
    ];
    let mut state = 13u32;
    let mut bytes = [0; 512];
    let mut cases = 0;
    for i in 0..1_000_000 {
        let mut s = match i % 4 {
            0 => "x warning [lower-symbol-platform] ",
            1 => " warning [lower-symbol-platform] x blank on web too",
            2 => " warning [",
            _ => "",
        }
        .as_bytes()
        .to_vec();
        for _ in 0..(i % 11) {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            s.extend_from_slice(pieces[state as usize % pieces.len()].as_bytes());
        }
        if i % 3 == 0 {
            s.push(i as u8);
        }
        let web = k::cli_web_only_said(&s).unwrap();
        let n = k::cli_web_only_line(&s, state as u64, &mut bytes).unwrap();
        if let Ok(text) = std::str::from_utf8(&s) {
            assert_eq!(web, contract::web_only_said(text), "{s:?}");
            let want = contract::web_only_line(text, state as usize);
            assert_eq!(n, want.len() as i64, "{s:?}");
            assert_eq!(&bytes[..n as usize], want.as_bytes(), "{s:?}");
        } else {
            assert!(!web && n == -2, "{s:?}");
        }
        cases += 1;
    }
    println!("{cases}");
}

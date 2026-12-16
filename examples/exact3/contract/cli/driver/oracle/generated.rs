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
    let limit: usize = std::env::args()
        .nth(1)
        .map(|s| s.parse().unwrap())
        .unwrap_or(1_000_000);
    let ids = [
        "lower-symbol-platform",
        "forma-unreachable",
        "style-undrawn",
        "lower-header-nested",
        "lower-symbol-alias",
        "未知",
        "",
    ];
    for i in 0..limit {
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
        let id = ids[i % ids.len()];
        let message = String::from_utf8_lossy(&s);
        let warning = contract::CompileError {
            pass: "warning",
            id: id.into(),
            message: message.to_string(),
            span: Default::default(),
            file: None,
            related: Box::new([]),
        };
        let rank = contract::warning_rank(&warning);
        assert_eq!(
            k::cli_warning_rank(id.as_bytes(), message.as_bytes()).unwrap(),
            u32::from(rank)
        );
        assert_eq!(
            k::cli_web_only(id.as_bytes(), message.as_bytes()).unwrap(),
            contract::web_only(&warning)
        );
        assert_eq!(
            k::cli_information(id.as_bytes()).unwrap(),
            contract::information(&warning)
        );
        let mut other = warning.clone();
        other.id = ids[state as usize % ids.len()].into();
        let mut text = id.as_bytes().to_vec();
        text.extend(message.as_bytes());
        let second = text.len() as u32;
        text.extend(other.id.as_bytes());
        let middle = text.len() as u32;
        text.extend(message.as_bytes());
        let ends = [id.len() as u32, second, middle, text.len() as u32];
        let mut order = [99; 2];
        assert_eq!(
            k::cli_driver_warning_order(&text, &ends, &mut order).unwrap(),
            2
        );
        assert_eq!(
            order,
            if rank <= contract::warning_rank(&other) {
                [0, 1]
            } else {
                [1, 0]
            }
        );
        cases += 1;
    }
    println!("{cases}");
}

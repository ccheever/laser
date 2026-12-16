use exact_core_plan::*;

fn main() {
    columns();
    // Set::encode cannot emit a malformed string. For one ASCII Str
    // entry, check the ABI length contract independently in usize.
    for (n, bytes) in [
        (0u32, &b""[..]), (1, b""), (2, b"AB"), (3, b"AB"),
        (u32::MAX - 9, b""), (u32::MAX - 8, b""),
        (u32::MAX, b""), (u32::MAX - 5, b"AB"),
    ] {
        let mut wire = vec![1, 0, 0, 1, 0];
        wire.extend(n.to_le_bytes());
        wire.extend(bytes);
        let refused = usize::try_from(n).unwrap() != wire[9..].len();
        println!("str_length\t{}\t{}", hex(&wire), u8::from(refused));
    }
    integral();
    // The full engine and paged source chains from src/tests.rs, followed
    // by single operations, order reversals and seeded compositions.
    for (i, start) in [READS, CALL_SENDS, HTTP_SENDS, SOURCES, SCHEDULED_HTTP_SENDS]
        .iter()
        .enumerate()
    {
        let mut seed = 0xc03015u32;
        for input in [
            "5023", "6", "", "0", "1", "2", "3", "4", "5", "32", "33", "65", "56", "0123456", "-",
            "-", "-",
        ] {
            let random: String = (0..12)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (b'0' + ((seed >> 12) % 7) as u8) as char
                })
                .collect();
            let ops = if input == "-" { &random } else { input };
            let mut s = **start;
            for op in ops.bytes() {
                s = match op {
                    b'0' => s.with_viewport(),
                    b'1' => s.with_terminal_surface(),
                    b'2' => s.with_host_facts(),
                    b'3' => s.with_page(),
                    b'4' => s.with_accounts(),
                    b'5' => s.with_members(),
                    b'6' => s.with_pages(),
                    _ => unreachable!(),
                }
            }
            println!(
                "source\t{i}\t{ops}\t{}\t{}",
                s.reads_page() as u32,
                s.has_schedule() as u32
            );
        }
    }
}

fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}

fn columns() {
    use exact_core::scene_delta::columns::Kind::*;
    use exact_plan::Value as V;
    let mut table = vec![];
    for prop in (0..=333).chain([65535]) {
        table.push(carried_kind(prop).map_or(255, |k| k as u8));
        if prop % 32 == 31 || prop == 333 || prop == 65535 {
            println!(
                "kinds\t{}\t{}",
                prop as usize + 1 - table.len(),
                hex(&table)
            );
            table.clear();
        }
        println!("line\t{prop}\t{}", (COLUMNS.store.line)(prop));
    }
    let mut cases = vec![
        vec![],
        vec![
            (5, Bool, V::Bool(false)),
            (10, Bool, V::Bool(false)),
            (13, Int, V::Number(-2.0)),
        ],
    ];
    for p in [5, 10, 24, 25, 26, 29, 31] {
        for on in [true, false] {
            cases.push(vec![(p, Bool, V::Bool(on))]);
        }
    }
    for p in [26, 28, 73, 224, 231] {
        for s in [
            "true",
            "false",
            "off",
            "polite",
            "assertive",
            "vertical",
            "vertical!",
            "verticaL",
            "tRue",
            "ofs",
            "",
        ] {
            cases.push(vec![(p, Str, V::from(s))]);
        }
    }
    for (n, lo, hi) in [
        ("bad", "0", "2"),
        ("5", "", ""),
        ("-1", "1", "2"),
        ("1", "0", "3"),
        ("10", "20", "1"),
        ("7", "3", "3"),
        ("2", "0", "1"),
        (" 2.5e-2\u{3000}", "-0.1", "1.5"),
        ("inf", "NaN", "-inf"),
        ("3e38", "-3e38", "3e38"),
        ("0.0000005", "0", "1"),
        ("0.00000049999994", "0", "1"),
        ("0.9999995", "0", "1"),
        ("1", "0", "1"),
        ("0", "0", "1"),
        ("1.0000001", "0", "1"),
    ] {
        cases.push(vec![
            (256, Str, V::from(n)),
            (257, Str, V::from(lo)),
            (258, Str, V::from(hi)),
        ]);
    }
    for special in ["0", "-0", "inf", "-inf", "NaN", "1e-45"] {
        for i in 0..3 {
            let mut fields = ["0.5", "0", "1"];
            fields[i] = special;
            cases.push(vec![
                (256, Str, V::from(fields[0])),
                (257, Str, V::from(fields[1])),
                (258, Str, V::from(fields[2])),
            ]);
        }
    }
    cases.push(vec![(256, Str, V::from("12.34"))]);
    cases.push(vec![
        (5, Float, V::Number(-1.0)),
        (10, Int, V::Number(0.0)),
        (13, Int, V::Number(-1.0)),
    ]);
    for c in [
        '\t', '\n', '\r', '\u{b}', '\u{c}', '\u{85}', '\u{a0}', '\u{1680}', '\u{2000}', '\u{200a}',
        '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}', '\u{200b}', '\u{feff}',
        '\u{8}',
    ] {
        cases.push(vec![(256, Str, V::from(format!("{c}25{c}")))]);
    }
    for (i, rows) in cases.into_iter().enumerate() {
        let mut session = exact_core::CoreSession::new(i as u64 + 1);
        session
            .turn(|turn| {
                let id = turn.create_text("item")?;
                for (p, k, v) in rows {
                    assert!((COLUMNS.publish)(COLUMNS.store, turn, id, p, k, Some(&v))?);
                }
                Ok(())
            })
            .unwrap();
        let props = session.reader().node_at(0).unwrap().properties;
        state(&props, 9, [8, 4]);
    }
}

fn state(p: &exact_core::scene_delta::Properties, flags: u32, masks: [u32; 2]) {
    let mut bytes = Vec::new();
    if let Some(set) = p.carried() {
        set.encode(&mut bytes)
    } else {
        bytes.extend([0, 0])
    }
    let f = (COLUMNS.flags)(p, flags, masks);
    let (b, v) = (COLUMNS.state)(p);
    println!(
        "state\t{}\t{flags}\t{}\t{}\t{f}\t{b}\t{v}",
        hex(&bytes),
        masks[0],
        masks[1]
    );
}

fn integral() {
    let class = |x: f64| if x.is_nan() { 0x7ff8000000000000 } else { x.to_bits() };
    let mut seed = 0xab67b32d013a5001u64;
    let fixed = [
        -f64::MAX,
        -1.5,
        -0.5,
        -0.0,
        0.0,
        f64::from_bits(1),
        0.49999999999999994,
        0.5,
        1.0,
        1.5,
        2.5,
        1023.5,
        1024.0,
        65534.5,
        1e6,
        4503599627370496.0,
        f64::MAX,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(0x7ff8000000000042),
        f64::from_bits(0xfff8000000000042),
    ];
    for x in fixed.into_iter().chain((0..48).map(|_| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        f64::from_bits(seed & 0xffef_ffff_ffff_ffff)
    })) {
        println!(
            "integral\t{}\t{}\t{}\t{}\t{}",
            x.to_bits(),
            class(libm::trunc(x)),
            class(libm::round(x)),
            class(x.trunc()),
            class(x.round())
        );
    }
}

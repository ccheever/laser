// Record framing is internal to the test runner. The Rust tree supplying
// expected designs is the unmodified release build.
fn check_design(s: &str) {
    let expected = exact_forma::parse(s);
    let got = adapted_design::parse(s);
    assert_eq!(got, expected, "design {s:?}");
}
fn replay_designs(scales: bool) {
    use std::io::Read;
    let mut data = Vec::new();
    std::io::stdin().read_to_end(&mut data).unwrap();
    let mut rest = data.as_slice();
    let mut count = 0usize;
    while !rest.is_empty() {
        let n = u64::from_le_bytes(rest[..8].try_into().unwrap()) as usize;
        let (src, tail) = rest[8..].split_at(n);
        rest = tail;
        let s = std::str::from_utf8(src).unwrap();
        if scales {
            check_scale(s)
        } else {
            check_design(s)
        }
        count += 1;
    }
    println!("{count}");
}
fn generate_designs(limit: usize) {
    let mut seed = 713u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize
    };
    let mut valid = 0;
    let mut refused = 0;
    let mut invalid = 0;
    let mut buffer = vec![0; 8192];
    for i in 0..limit {
        let tag = (i % 256) as u8;
        let mut bytes = b"forma t\ntheme\n  n = ".to_vec();
        bytes.push(tag);
        if std::str::from_utf8(&bytes).is_err() {
            let code = fv_bindings::forma_parse(
                &bytes,
                &mut [0; 36],
                &mut [0; 128],
                &mut [0; 128],
                &mut buffer,
            )
            .unwrap();
            assert_eq!(code >> 32, 3, "{bytes:?}");
            invalid += 1;
        }
        let name = next();
        let mut s=match i%8 {
            0=>format!("forma c{name}\naxes\n  theme = dark | light\ntheme\n  a = #123\n    when theme=dark: #{name:x}\n"),
            1=>format!("forma c{name}\nicons\n  icon.a = icon(svg \"a/{name}\")\n"),
            2=>format!("forma p\ndials\n  r: number = {name} in 0..2\ntheme\n  a=calc(r * 2px)\n"),
            3=>format!("forma p\ncomponent C{name}\n  params\n    a: color = #123\nparams\n  C{name}.a = #def\n"),
            4=>format!("forma p\ntheme\n  pkg.foo{name}: length = calc((space.md + 2px) * 2)\nexports\n  pkg.foo{name}\n"),
            5=>format!("forma p\r\n// {name}\r\ntheme\r\n  a = #fff label=\"漢字\"\r\n"),
            6=>format!("forma p\ntheme\n  a = {}{}{}\n","(".repeat(i%41),name,")".repeat(i%41)),
            _=>format!("forma p\ntheme\n  a = #abc\n  b = {}{name}",char::from(tag)),
        };
        let replacements = [
            "",
            "\r\n",
            "\u{2003}",
            "\0",
            "\u{7f}",
            "\n    when a=b: x\n",
            "\t",
            " \"x\ny\"",
            "////",
            "..",
            ":",
            "=",
            "\\",
            "()",
        ];
        for _ in 0..next() % 4 {
            let a = next() % (s.len() + 1);
            let b = (a + next() % 4).min(s.len());
            if s.is_char_boundary(a) && s.is_char_boundary(b) {
                s.replace_range(a..b, replacements[next() % replacements.len()]);
            }
        }
        let expected = exact_forma::parse(&s);
        let got = adapted_design::parse(&s);
        assert_eq!(got, expected, "seed 713 case {i} {s:?}");
        if got.is_ok() {
            valid += 1
        } else {
            refused += 1
        }
    }
    for source in [
        "".to_string(),
        format!("forma p\ntheme\n  x = {}\n", "(".repeat(65536)),
        format!("forma p\ntheme\n  x = {}\n", "a".repeat(1 << 20)),
    ] {
        check_design(&source)
    }
    println!(
        "{}",
        json!({"accepted":valid,"refused":refused,"invalid_utf8":invalid,"seed":713})
    );
}
fn scale_index(name: &str) -> u32 {
    use exact_kernel_style::style::scale;
    scale::row(name).map_or(u32::MAX, |row| {
        scale::names().position(|s| s == row.name).unwrap() as u32
    })
}
fn check_scale(name: &str) {
    assert_eq!(
        fv_bindings::cli_fv_scale_index(name.as_bytes()).unwrap(),
        scale_index(name),
        "{name:?}"
    );
}
fn generate_scales(limit: usize) {
    let names: Vec<_> = exact_kernel_style::style::scale::names().collect();
    for name in &names {
        check_scale(name);
    }
    let mut seed = 157u64;
    let mut found = 0;
    for i in 0..limit {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut name = names[(seed >> 32) as usize % names.len()].to_owned();
        let at = (seed as usize >> 8) % name.len();
        match i % 5 {
            0 => name.replace_range(at..at + 1, &char::from((seed >> 12) as u8).to_string()),
            1 => name.truncate(at),
            2 => name.push_str(&seed.to_string()),
            3 => name.make_ascii_uppercase(),
            _ => (),
        }
        check_scale(&name);
        found += usize::from(scale_index(&name) != u32::MAX);
    }
    println!(
        "{}",
        json!({"found":found,"missing":limit-found,"seed":157,"table":names.len()})
    );
}

// Construct a well-typed diagnostic for the stock oracle, then corrupt
// only the outer directory. Invalid directories have no typed Rust value.
fn generate_packets(limit: usize) {
    let mut seed = 479u64;
    let mut dst = [0; 4096];
    for i in 0..limit {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let tag = (i % 256) as u8;
        let unit = char::from_u32((seed >> 32) as u32 % 0x110000).unwrap_or('é');
        let file = format!("{}{}{}", char::from(tag), unit, seed);
        let d = exact_forma::Diagnostic {
            id: "forma-view",
            line: if i % 3 == 0 { u32::MAX } else { seed as u32 },
            col: (seed >> 32) as u32,
            message: if i % 11 == 0 {
                String::new()
            } else {
                format!(
                    "\t{file}\n\"\\{}",
                    unit.to_string().repeat(seed as usize % 41)
                )
            },
        };
        let mut l = Loan::default();
        l.text(&file);
        l.opt(None);
        l.diag(&d);
        let mut s = l.packet();
        let expected = answers::diagnostic(&file, &d).to_string();
        let n = fv_bindings::cli_fv_write(2, 0, &s, &mut dst).unwrap();
        assert_eq!(n, expected.len() as i64);
        assert_eq!(&dst[..n as usize], expected.as_bytes());
        let short = seed as usize % expected.len();
        assert_eq!(
            fv_bindings::cli_fv_write(2, 0, &s, &mut dst[..short]).unwrap(),
            -1
        );
        match (i / 256) % 6 {
            0 => s.push(tag),
            1 => s.truncate(seed as usize % s.len()),
            2 => s[..4].copy_from_slice(&(u32::MAX - tag as u32).to_le_bytes()),
            3 => s[8..12].copy_from_slice(&(u32::MAX - tag as u32).to_le_bytes()),
            4 => s[52] = 0xff,
            _ => s[4..8].copy_from_slice(&(53 + tag as u32).to_le_bytes()),
        }
        assert_eq!(
            fv_bindings::cli_fv_write(tag as u32, seed, &s, &mut dst).unwrap(),
            -2
        );
    }
    println!(
        "{}",
        json!({"accepted":limit,"malformed":limit,"short":limit,"seed":479})
    );
}

include!(env!("REFERENCE"));
include!(env!("BINDINGS"));
use reach::EdgeMargin as Margin;

fn pack(m: Option<Margin>) -> (u32, u64, u64) {
    match m {
        None => (0, 0, 0),
        Some(Margin::StartOnly(None)) => (8, 0, 0),
        Some(Margin::Uniform([(x, a), (y, b)]) | Margin::StartOnly(Some([(x, a), (y, b)]))) => (
            1 + 2 * a as u32 + 4 * b as u32 + 8 * matches!(m, Some(Margin::StartOnly(_))) as u32,
            x.to_bits(),
            y.to_bits(),
        ),
    }
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::new();
    for b in bytes {
        write!(&mut s, "{b:02x}").unwrap();
    }
    s
}

fn parse(bytes: &[u8], record: bool) {
    let m = std::str::from_utf8(bytes).ok().and_then(Margin::parse);
    let (tag, a, b) = pack(m);
    let mut row = [ffi::WebWindowsDecimal::default()];
    let mut digits = [0u8; 806];
    let mut chunks = bytes.chunks(1 + bytes.len() % 7);
    let mut status = 16;
    for chunk in &mut chunks {
        status = ffi::web_margin_part(chunk, false, &mut row, &mut digits).unwrap();
        if status != 16 {
            break;
        }
    }
    if status == 16 {
        status = ffi::web_margin_part(&[], true, &mut row, &mut digits).unwrap();
    }
    assert_eq!(status, tag as i32, "chunked {bytes:?}");
    if status != 0 {
        assert_eq!((row[0].before, row[0].after), (a, b), "chunked {bytes:?}");
    }
    let mut dst = [0; 2];
    let actual = ffi::web_margin_parse(bytes, &mut dst).unwrap();
    assert_eq!((actual, dst), (tag as i32, [a, b]), "{bytes:?}");
    if let Some(m) = m {
        assert_eq!(ffi::web_margin_nonzero(tag, a, b).unwrap(), m.nonzero());
        assert_eq!(ffi::web_margin_parse(bytes, &mut dst[..1]).unwrap(), -1);
    }
    if record {
        println!("m {} {tag} {a} {b}", hex(bytes));
    }
}

fn fuzz() {
    let mut counts = [0u32; 3];
    let mut seed = 19583u32;
    let mut pick = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % n
    };
    let spaces = ["", " ", "\x0b", "\t\n", "\r", "\x0c", "\u{a0}"];
    let units = ["px", "PX", "pX", "%", "", "px%", "em"];
    let numbers = [
        "0",
        "-0",
        "-1",
        "1e999",
        "-1e-999",
        "NaN",
        "inf",
        "1.",
        "+.5",
        "1e",
        "",
        "2.2250738585072014e-308",
    ];
    for _ in 0..1_000_000 {
        let mut s = spaces[pick(7)].to_owned();
        for _ in 0..1 + pick(3) {
            if pick(3) == 0 {
                s.push_str(&format!("{}.{}e-{}", pick(1000), pick(10000), pick(350)));
            } else {
                s.push_str(numbers[pick(numbers.len())]);
            }
            s.push_str(units[pick(7)]);
            if pick(4) != 0 {
                s.push_str(spaces[pick(7)]);
            }
        }
        let mut bytes = s.into_bytes();
        if pick(7) == 0 {
            bytes.push(pick(256) as u8);
        }
        parse(&bytes, false);
        counts[0] += 1;
    }
    let hooks = [
        "scroll-binding",
        "restore-row",
        "element-reached",
        "window-before",
        "window-after",
        "window-reached",
    ];
    let symbols = [
        "",
        "sf/",
        "checkmark",
        "forward-chevron",
        "chevron.right",
        "chevron.forward",
        "height",
        "a",
        "\x00",
        "端",
        "sf/person",
    ];
    let mut buf = [0u8; 2048];
    for i in 0..1_000_000 {
        let mut name = if pick(4) != 0 { "symbol:" } else { "symbol" }.to_owned();
        name.push_str(&"sf/".repeat(pick(6)));
        name.push_str(symbols[pick(symbols.len())]);
        if i % 2 == 1 {
            name.push(char::from(pick(256) as u8));
        }
        let marked = pick(4) != 0;
        let sized = pick(2) == 0;
        let tag = ffi::web_grouped_symbol_mark(name.as_bytes(), marked, sized).unwrap();
        assert_eq!(
            tag,
            symbols::mark(&name, marked, sized),
            "symbol {name:?} {marked} {sized}"
        );
        counts[1] += 1;
        let mut order = hooks;
        for j in 1..6 {
            order.swap(j, pick(j + 1));
        }
        let mut text = format!("{name}:\n");
        for (j, key) in order.iter().enumerate() {
            if j == i % 10 {
                continue;
            }
            let hook = format!("/*control.{key}*/");
            text.push_str(&hook);
            if pick(16) == 0 {
                text.push_str(&hook);
            }
        }
        let opts = pick(16);
        let rust = list_window::route_restore(
            &text,
            opts & 1 != 0,
            opts & 2 != 0,
            opts & 4 != 0,
            opts & 8 != 0,
        );
        let mut detail = [0];
        let n = ffi::web_window_route_restore(text.as_bytes(), opts as u32, &mut detail, &mut buf)
            .unwrap();
        let (len, expected) = match rust {
            Ok(v) => {
                assert!(n >= 0, "{text:?}");
                (n, v)
            }
            Err(e) => {
                assert_eq!(n, -3, "{text:?}");
                (ffi::web_window_route_error(detail[0], &mut buf).unwrap(), e)
            }
        };
        assert_eq!(
            &buf[..len as usize],
            expected.as_bytes(),
            "restore {text:?} {opts}"
        );
        counts[2] += 1;
    }
    println!("{} {} {}", counts[0], counts[1], counts[2]);
}

fn main() {
    if std::env::args().nth(1).is_some() {
        return fuzz();
    }
    for s in EDGES.iter().copied().chain([
        "",
        "1",
        "%",
        "px",
        "0PX",
        "12pX 8%",
        "-0%",
        "2.25px 0%",
        "3.%",
        "-1px",
        "1e-3px",
        "-1e-999px",
        "1e999%",
        "NaN%",
        "infpx",
        "\t+3px\n4%\r",
        "1px 2px 3px",
        "1px\x0b2px",
        "épx",
        "1% bad",
        "1% \x0c",
        "5e-324px",
    ]) {
        parse(s.as_bytes(), true);
    }
    parse(&[255], true);
    for count in [799, 800, 801, 5000, 65535, 65536, 65537] {
        for word in [
            format!("{}1.25PX -0%", "0".repeat(count)),
            format!("1.{}1%", "0".repeat(count)),
            format!("{}e-{}px", "1".repeat(count), count),
            format!("{}px", "9".repeat(count)),
        ] {
            parse(word.as_bytes(), false);
        }
    }
    for input in [
        "0px 1%",
        "1% 0px",
        "0% 0px",
        "-0PX -0%",
        "-.1px",
        "0px 0%",
        "1x",
        "1py",
        "px 1px",
        "1px 1px X",
        "1p",
        "1e308%",
        "2.4703282292062327e-324px",
        "2.4703282292062328e-324px",
    ] {
        parse(input.as_bytes(), false);
    }
    let mut buf = vec![0; 65536];
    let scripts = scripts(&mut buf);
    let (selection, restore) = policies(&mut buf);
    let (mut switches, mut short) = (0, 0);
    for (i, m) in [
        None,
        Some(Margin::default()),
        Margin::parse("0px 50%"),
        Some(Margin::start_only(None)),
        Some(Margin::start_only(Margin::parse("12.5% -0px"))),
    ]
    .into_iter()
    .enumerate()
    {
        let (tag, a, b) = pack(m);
        assert_eq!(
            ffi::web_margin_start_only(tag).unwrap(),
            pack(Some(Margin::start_only(m))).0
        );
        assert_eq!(
            ffi::web_margin_uniform(tag).unwrap(),
            pack(m.and_then(Margin::uniform)).0
        );
        for flags in 0u32..128 {
            let bit = |mask: u32| flags & mask != 0;
            let expected = reach::runtime(
                bit(1),
                bit(2),
                bit(4),
                (bit(8), bit(16)),
                bit(32),
                bit(64),
                m,
            );
            let n = expected.len();
            let actual = ffi::web_reach_runtime(flags, tag, a, b, &mut buf[..n]).unwrap();
            assert_eq!(actual, n as i64, "flags={flags}, tag={tag}");
            assert_eq!(
                std::str::from_utf8(&buf[..n]).unwrap(),
                expected,
                "flags={flags}, tag={tag}"
            );
            switches += 1;
            assert_eq!(
                ffi::web_reach_runtime(flags, tag, a, b, &mut buf[..n - 1]).unwrap(),
                -1
            );
            short += 1;
            if [2, 33, 93, 127].contains(&flags) || flags == i as u32 {
                println!("r {flags} {tag} {a} {b} {}", hex(expected.as_bytes()));
            }
        }
    }
    println!("counts {switches} {short} {scripts} {selection} {restore}");
}

fn scripts(buf: &mut [u8]) -> usize {
    let mut tested = 0;
    let mut seed = 8192u32;
    let full = (1 << 25) - 1;
    let mut cases = vec![
        (6, 14),
        (10, 14),
        (0, 14),
        (10, 0),
        (6 | (1 << 20) | (3 << 23), 1),
        (full, 1023),
        (full, 1022),
        (0x140b2d, 234),
        (0x198c65a, 789),
    ];
    let kept = cases.len();
    for _ in 0..128 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push((seed & full, seed.rotate_left(14) & 1023));
    }
    for (i, (mask, opts)) in cases.into_iter().enumerate() {
        let m = [
            None,
            Margin::parse("0px"),
            Some(Margin::default()),
            Margin::parse("5% 8px"),
        ][i % 4];
        let (tag, a, b) = pack(m);
        let bit = |i: u32| opts & (1u32 << i) != 0;
        let selection = list_window::Selection::unpack(mask, m);
        let expected = list_window::runtime(
            bit(0),
            (bit(1), bit(2)),
            bit(3),
            selection,
            bit(4),
            bit(5),
            bit(6),
            (bit(7), bit(8), bit(9)),
        )
        .unwrap();
        let n = ffi::web_window_runtime(mask, opts, tag, a, b, buf).unwrap();
        let got = &buf[..usize::try_from(n).unwrap()];
        if got != expected.as_bytes() {
            let loc = got
                .iter()
                .zip(expected.as_bytes())
                .take_while(|(x, y)| x == y)
                .count();
            let around = |s: &[u8]| {
                String::from_utf8_lossy(&s[loc.saturating_sub(50)..(loc + 120).min(s.len())])
                    .into_owned()
            };
            panic!(
                "case {i} mask={mask} opts={opts} at {loc}:\nK {}\nR {}",
                around(got),
                around(expected.as_bytes())
            );
        }
        tested += 1;
        if i < kept {
            println!("w {mask} {opts} {tag} {a} {b} {}", hex(expected.as_bytes()));
        }
    }
    tested
}

fn policies(buf: &mut [u8]) -> (usize, usize) {
    let (mut selection, mut restore) = (0, 0);
    let mut state = [0u64; 4];
    let mut reference = list_window::Selection::default();
    let mut seed = 562773u32;
    for i in 0..256 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mask = seed & 0x36f849;
        let m = [
            None,
            Margin::parse("0px"),
            Some(Margin::default()),
            Margin::parse("5% 8px"),
        ][i % 4];
        let (tag, a, b) = pack(m);
        let old = state;
        if i % 5 == 4 {
            let extra = list_window::Selection::unpack(mask | 1 << 23, m);
            reference.merge_from(&extra);
            assert!(ffi::web_window_merge(&mut state, mask | 1 << 23, tag, a, b).unwrap());
        } else {
            reference.add(mask, m);
            assert!(ffi::web_list_window_select(&mut state, mask, tag, a, b).unwrap());
            state[0] = ffi::web_window_include_lazy(state[0] as u32, mask).unwrap() as u64;
        }
        let answer = reference.packed();
        assert_eq!(state, answer, "selection {i}");
        selection += 1;
        if i < 20 {
            let op = if i % 5 == 4 { mask | 1 << 23 } else { mask };
            println!(
                "s {} {op} {tag} {a} {b} {}",
                old.map(|x| x.to_string()).join(" "),
                answer.map(|x| x.to_string()).join(" ")
            );
        }
        if i % 4 == 3 {
            state = [0; 4];
            reference = Default::default();
        }
    }
    let hooks = [
        "window-reached",
        "window-before",
        "element-reached",
        "restore-row",
        "scroll-binding",
        "window-after",
    ];
    for opts in 0..28 {
        let mut names = hooks.to_vec();
        if opts >= 22 {
            names.push(hooks[opts - 22]);
        } else if opts >= 16 {
            names.remove(opts - 16);
        }
        let source = names
            .iter()
            .map(|name| format!("/*control.{name}*/"))
            .collect::<Vec<_>>()
            .join(" a ");
        let expected = list_window::route_restore(
            &source,
            opts & 1 != 0,
            opts & 2 != 0,
            opts & 4 != 0,
            opts & 8 != 0,
        );
        let mut detail = [0];
        let n = ffi::web_window_route_restore(source.as_bytes(), opts as u32, &mut detail, buf)
            .unwrap();
        let (status, bytes) = match expected {
            Ok(text) => {
                assert!(n >= 0);
                (n, text)
            }
            Err(text) => {
                assert_eq!(n, -3);
                (ffi::web_window_route_error(detail[0], buf).unwrap(), text)
            }
        };
        assert_eq!(&buf[..status as usize], bytes.as_bytes());
        println!(
            "t {opts} {} {}",
            hex(source.as_bytes()),
            hex(bytes.as_bytes())
        );
        restore += 1;
    }
    (selection, restore)
}

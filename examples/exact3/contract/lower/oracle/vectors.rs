// The private helpers are the unedited modules staged beside this driver.
#![allow(dead_code)]
mod error;
use contract_syntax::Span;

fn op<T: TryFrom<usize> + Into<u64>>(n: usize) {
    let width = std::mem::size_of::<T>() * 8;
    let (status, value) = match error::operand::<T>(n, Span::default(), |m| format!("past {m}")) {
        Ok(v) => (0, v.into()),
        Err(e) => {
            assert_eq!(e.id, contract_lower::OPERAND_LIMIT);
            (1, e.message.strip_prefix("past ").unwrap().parse().unwrap())
        }
    };
    println!("operand\t{width}\t{n}\t{status}\t{value}");
}

fn main() {
    println!("identity\t{}", contract_lower::compiler_identity());
    diagnostic_cases();
    warning_cases();
    style_cases();
    // Harvest the integer expressions and the local counter from the live test.
    let test = include_str!("error.rs").split_once("#[test]").unwrap().1;
    let number = |x: &str| x.replace('_', "").parse::<usize>().unwrap();
    let cases: Vec<usize> = test
        .split("operand::<")
        .skip(1)
        .map(|call| {
            let n = call.split_once(">(").unwrap().1.split_once(',').unwrap().0;
            match n.split_once(" << ") {
                Some((n, bits)) => number(n) << number(bits),
                None => number(n),
            }
        })
        .collect();
    assert_eq!(cases.len(), 3);
    let first = number(
        test.split_once("let mut locals = ")
            .unwrap()
            .1
            .split_once(';')
            .unwrap()
            .0,
    );
    let mut seed = 0x1245_1139_u32;
    for n in [
        0,
        1,
        254,
        255,
        256,
        first,
        cases[0],
        cases[1],
        cases[2] - 1,
        cases[2],
        usize::MAX,
    ]
    .into_iter()
    .chain((0..12).map(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as usize
    })) {
        op::<u8>(n);
        op::<u16>(n);
        op::<u32>(n);
        op::<u64>(n);
    }
    for mut locals in [0, 1, 32767, u16::try_from(first).unwrap()] {
        for _ in 0..2 {
            let before = locals;
            let at = error::next_local(&mut locals, Span::default())
                .map(u32::from)
                .unwrap_or(u32::MAX);
            println!("local\t{before}\t{at}\t{locals}");
        }
    }
}

use contract_lower::{MAX_WARNINGS, warning_rank as public};
use error::LowerError;
mod warning_rank;
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
fn words(v: &[u32]) -> String {
    hex(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}
fn make(id: &'static str, text: &str, at: Span) -> LowerError {
    error::err::<()>(id, text, at).unwrap_err()
}
fn diagnostic_cases() {
    for (id, m, s) in [
        ("", "", Span::default()),
        ("lower-syntax", "first [x] – 字", Span::point(10, 9)),
        (
            "lower-operand-limit",
            "past 65535",
            Span::at(u32::MAX, 12340, 34567, 19),
        ),
        ("µ", "line\n\t2", Span::at(100, 0, 234, 80)),
    ] {
        let d = make(id, m, s);
        let one = error::err_one(id, m, s);
        assert_eq!(one, [d.clone()]);
        let mut bytes = d.id.as_bytes().to_vec();
        let mid = bytes.len() as u32;
        bytes.extend_from_slice(d.message.as_bytes());
        let attrs = [
            0,
            mid,
            mid,
            bytes.len() as u32,
            s.source_id,
            s.line,
            s.col,
            s.end_col,
            0,
        ];
        println!(
            "display\t{}\t{}\t{}\t{}\t{}",
            hex(id.as_bytes()),
            hex(m.as_bytes()),
            words(&attrs),
            hex(&bytes),
            hex(d.to_string().as_bytes())
        );
    }
    let mut max = u16::MAX;
    let e = error::next_local(&mut max, Span::default()).unwrap_err();
    println!(
        "limit\t{}\t{}",
        hex(e.id.as_bytes()),
        hex(e.message.as_bytes())
    );
    let list = [
        ("a", "m", Span::at(1, 2, 3, 4)),
        ("a", "m", Span::at(1, 2, 9, 4)),
        ("a", "m", Span::at(1, 2, 3, 5)),
        ("a", "m", Span::at(1, 3, 3, 4)),
        ("a", "m", Span::at(2, 2, 3, 4)),
        ("a", "M", Span::at(1, 2, 3, 4)),
        ("b", "m", Span::at(1, 2, 3, 4)),
        ("a", "m", Span::at(1, 2, 3, 4)),
    ]
    .map(|(id, text, at)| make(id, text, at));
    for split in [0, 3, list.len()] {
        for limit in [0, 1, 2, 6, 20] {
            let got = error::merge_refusals(list[..split].to_vec(), list[split..].to_vec(), limit);
            assert_eq!(got, error::distinct_errors(list.to_vec(), limit));
            emit_order("merge", &list, &got, split, limit);
        }
    }
    emit_order("merge", &[], &[], 0, 20);
}
fn emit_order(tag: &str, list: &[LowerError], got: &[LowerError], split: usize, limit: usize) {
    let mut data = Vec::new();
    let mut rows = Vec::new();
    for d in list {
        for s in [d.id, d.message.as_str()] {
            rows.push(data.len() as u32);
            data.extend_from_slice(s.as_bytes());
            rows.push(data.len() as u32);
        }
        let s = d.span;
        rows.extend([s.source_id, s.line, s.col, s.end_col, 0]);
    }
    let order: Vec<u32> = got
        .iter()
        .map(|e| list.iter().position(|d| d == e).unwrap() as u32)
        .collect();
    println!(
        "{tag}\t{}\t{}\t{split}\t{limit}\t{}",
        hex(&data),
        words(&rows),
        words(&order)
    );
}
fn rank(id: &str, message: &str) {
    println!(
        "rank\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        hex(id.as_bytes()),
        hex(message.as_bytes()),
        public::rank(id, message),
        public::web_only(id, message),
        public::information(id),
        public::one_scheme_site(id, message),
        public::one_scheme_close(id, message)
    );
}
fn line(close: &str, sites: Vec<String>) {
    let mut data = Vec::new();
    let mut ends = Vec::new();
    for said in &sites {
        data.extend_from_slice(said.as_bytes());
        ends.push(data.len() as u32);
    }
    let result = public::one_scheme_line(close, &sites);
    println!(
        "line\t{}\t{}\t{}\t{}",
        hex(close.as_bytes()),
        hex(&data),
        words(&ends),
        hex(result.as_bytes())
    );
}
fn warning_cases() {
    let source = include_str!("warning_rank.rs");
    for id in source
        .split("match id {")
        .nth(1)
        .unwrap()
        .split("_ =>")
        .next()
        .unwrap()
        .split('"')
        .skip(1)
        .step_by(2)
    {
        rank(id, "");
        rank(&format!("{id}x"), "");
    }
    for id in [
        "lower-colour-one-scheme",
        "forma-unreachable",
        "style-undrawn",
        "",
        "unrelated",
    ] {
        for text in ["these ", "these", "a colour"] {
            rank(id, text);
        }
    }
    for m in [
        "",
        " blank on web too",
        "blank on web too",
        "x ships web (a), where it is blank",
        "x ships web (a) and linux (b), where it is blank",
        "x ships linux (a), where it is blank on web too",
        " ships web (, where it is blank) and linux",
        "x ships web (a) blank on web too",
        "æ ships , where it is blank",
    ] {
        rank("lower-symbol-platform", m);
        rank("lower-symbol-alias", m);
    }
    for size in [0, 1, 19, 20, 21, 32, 48] {
        let ids = [
            "lower-symbol-platform",
            "lower-symbol-alias",
            "other",
            "lower-delete-row",
            "lower-dialog-role",
        ];
        let list: Vec<_> = (0..size)
            .map(|i| make(ids[i % 5], " blank on web too", Span::point(i as u32, 0)))
            .collect();
        let mut sorted = list.clone();
        warning_rank::keep_first(&mut sorted);
        emit_order("keep", &list, &sorted, 0, MAX_WARNINGS);
    }
    // Read the three live fixture strings and their actual site lists.
    let tests = source.split("const SITE: &str =").nth(1).unwrap();
    let site = tests.split('"').nth(1).unwrap();
    for name in ["mixed", "tokens", "literal"] {
        let close = tests
            .split(&format!("let {name} = \""))
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        let nums = tests
            .split(&format!("one_scheme_line({name}, &sites(&["))
            .nth(1)
            .unwrap()
            .split(']')
            .next()
            .unwrap();
        line(
            close,
            nums.split(", ")
                .map(|s| site.replace(":4:9", &format!(":{s}:9")))
                .collect(),
        );
    }
    for close in [
        "",
        "] ",
        " colours now",
        " tokens say `contract build --json`",
        "these 2 tokens and colours stay",
        "these 3 colours and tokens stay",
        "`contract build --json`",
        "[x] each line above says how to repair it each line above says how to repair it",
        " (each token's line says its own repair)",
    ] {
        for n in 1..=4 {
            line(
                close,
                [
                    "a:1:2 warning [x]",
                    "no separator",
                    "é warning [µ]",
                    "f:0:1 warning [z]",
                ][..n]
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
            );
        }
    }
}

use contract_lower::{style_names as styles, tags};
use exact_kernel_style::StyleId;
mod style_names;
fn emit_lookup(name: &str) {
    let found = styles::lookup(name);
    let mut entry = Vec::new();
    let mut index = u32::MAX;
    if let Some(target) = found {
        let i = styles::STYLE_NAMES
            .iter()
            .position(|&(s, _, _)| s == name)
            .unwrap();
        index = i as u32;
        let (_, provenance, original) = &styles::STYLE_NAMES[i];
        assert_eq!(&target, original);
        let (tag, rows) = match target {
            tags::AttrTarget::Styles(ids) => (0, ids),
            tags::AttrTarget::Flex => (4, &[][..]),
            tags::AttrTarget::Shorthand => (5, &[][..]),
            _ => unreachable!(),
        };
        entry.extend([
            name.len() as u8,
            provenance.len() as u8,
            tag,
            rows.len() as u8,
        ]);
        entry.extend(rows.iter().map(|r| *r as u8));
        entry.extend_from_slice(name.as_bytes());
        entry.extend_from_slice(provenance.as_bytes());
    }
    println!("lookup\t{}\t{index}\t{}", hex(name.as_bytes()), hex(&entry));
}
fn emit_token(s: &str, rows: &[StyleId]) {
    let index = styles::renamed_token(s, rows).map_or(u32::MAX, |token| {
        styles::RENAMED_TOKENS
            .iter()
            .position(|x| *x == token)
            .unwrap() as u32
    });
    let ids: Vec<_> = rows.iter().map(|id| *id as u8).collect();
    println!("token\t{}\t{}\t{index}", hex(s.as_bytes()), hex(&ids));
}
fn style_cases() {
    use StyleId::*;
    let mut seen = std::collections::HashSet::new();
    let mut seed = 0x1081_u32;
    for &(name, _, _) in styles::STYLE_NAMES {
        assert!(seen.insert(name));
        emit_lookup(name);
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        if seed % 4 == 0 {
            let mut changed = name.to_owned();
            changed.insert((seed as usize) % name.len(), 'x');
            emit_lookup(&changed);
        }
    }
    let test = include_str!("style_names.rs")
        .split_once("#[test]")
        .unwrap()
        .1;
    let miss = test
        .split_once("lookup(\"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0;
    for name in [miss, "", "width\0", "é", "-exact", "FONT"] {
        emit_lookup(name);
    }
    for (i, &(old, new)) in styles::RENAMED_TOKENS.iter().enumerate() {
        let mut pair = vec![old.len() as u8, new.len() as u8];
        pair.extend(old.as_bytes());
        pair.extend(new.as_bytes());
        println!("rename\t{i}\t{}", hex(&pair));
        let id = match i {
            14 => CornerShape,
            17 => TextDecorationLine,
            18 => AnimationTimeline,
            _ => Transition,
        };
        for s in [
            old.to_owned(),
            old.to_ascii_uppercase(),
            format!("#{old}"),
            format!("x{old}"),
            format!("0{old}"),
            format!("A{old}"),
            format!("a{old}"),
            format!("url[{old}]"),
            format!("arl({old})"),
            format!("uzl({old})"),
            format!("urx({old})"),
            format!(" {old}_"),
            format!("URL({old})"),
            format!("µ{old}é"),
            format!("{old}url(x)"),
            format!("url(x){old}"),
            format!("_{old} {old}"),
            format!("url({old}"),
            new.to_owned(),
        ] {
            emit_token(&s, &[id]);
        }
        emit_token(old, &[LayoutTransition]);
        emit_token(old, &[]);
    }
    for r in [
        GridTemplateColumns,
        GridTemplateRows,
        GridColumn,
        GridRow,
        FontFamily,
        Animation,
        AnimationTimeline,
        TimelineScope,
        DragTimeline,
        ScrollTimelineName,
        ViewTimelineName,
        TextColor,
    ] {
        emit_token("platform-color(x) -apple-system-fill", &[Width, r]);
    }
    for s in [
        "spring(0.5) tint-color",
        "exit-animation, tint-color",
        "tint-color1",
        "tint-color-",
        "_tint-color",
        "##tint-color",
        "-tint-color",
        "1tint-color",
        "url(foo)TINT-COLOR",
        "URL(spring()) tint-color",
        "url(x)url(tint-color)",
        "unclosed url(tint-color",
        "",
    ] {
        emit_token(s, &[Transition]);
    }
    for rows in [
        &[][..],
        &[PressScale],
        &[PressOpacity],
        &[PressScale, PressOpacity],
        &[Width],
    ] {
        for n in [
            f64::NEG_INFINITY,
            -1.0,
            -0.0,
            0.0,
            f64::from_bits(1),
            0.97,
            1.0,
            f64::from_bits(1f64.to_bits() + 1),
            f64::INFINITY,
            f64::NAN,
        ] {
            let name = "press–x";
            let msg = style_names::press_refusal(rows, n, name).unwrap_or_default();
            let ids: Vec<_> = rows.iter().map(|id| *id as u8).collect();
            println!(
                "press\t{}\t{}\t{}\t{}",
                hex(&ids),
                n.to_bits(),
                hex(name.as_bytes()),
                hex(msg.as_bytes())
            );
        }
    }
}

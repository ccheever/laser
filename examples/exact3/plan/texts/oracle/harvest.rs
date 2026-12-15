mod i18n;
mod surface;
use exact_plan::strings::*;
use std::io::{self, Write};

fn vector(op: u8, input: &[u8], expected: &[u8]) {
    let mut stdout = io::stdout().lock();
    stdout.write_all(&[op]).unwrap();
    for bytes in [input, expected] {
        stdout
            .write_all(&u32::try_from(bytes.len()).unwrap().to_le_bytes())
            .unwrap();
        stdout.write_all(bytes).unwrap();
    }
}

fn main() {
    strings();
    slot_edges();
    unvalidated_tables();
    i18n::harvest();
    surface::harvest();
    for s in [
        "",
        "ca-gregory-hc-h23",
        "hc-h11-hc-h12",
        "HC-H12",
        "hc-h24",
        "u-Hc-h23-n",
        "hc",
        "hc-h123",
        "hc-h23-n",
        "hc-h1",
        "hc-h2",
        "hc-12",
        "hc-h22",
        "hc-x12",
        "hc-h13-hc-h23",
        "-hc-h12",
        "hc-H23-",
        "hh-h12",
        "ac-h12",
        "hc-",
    ] {
        let c = hour_cycle(s).map_or(0, |s| s[1..].parse::<u8>().unwrap());
        vector(1, s.as_bytes(), &[c]);
    }
}
mod wire;
use exact_plan::{builder::PlanBuilder, PlanError, TypeKind, Value};
use std::cell::RefCell;
use wire::*;

fn interpolation(s: &str, value: Option<&str>, limit: usize) {
    let mut x = input(s);
    vector(
        2,
        &x,
        validate_message(s).err().unwrap_or_default().as_bytes(),
    );
    let mut spans = vec![];
    for name in placeholders(s) {
        word(&mut spans, name.as_ptr() as usize - s.as_ptr() as usize);
        word(&mut spans, name.len());
    }
    vector(3, &x, &spans);
    x.extend((limit as u64).to_le_bytes());
    let calls = RefCell::new(Vec::new());
    let answer = fill(
        s,
        |k| {
            calls.borrow_mut().push(k.to_string());
            value
        },
        limit,
    );
    for k in calls.into_inner() {
        vector(4, &x, &[&[2][..], k.as_bytes()].concat());
        x.push(value.is_some() as u8);
        if let Some(v) = value {
            string(&mut x, v)
        }
    }
    let mut expected = vec![answer.is_some() as u8];
    if let Some(a) = answer {
        expected.extend(a.as_bytes())
    }
    vector(4, &x, &expected);
}

fn strings() {
    for (text, v, n) in [
        (r"Hi {$name}, {count} \{literal\} \\", Some("Ada"), 100),
        ("{$n :number}", Some("1"), 100),
        ("{$missing}", None, 10),
        ("{x}{x}", Some("é"), 4),
        ("{x}{x}", Some("é"), 3),
        ("!{x}", Some("abc"), 3),
        ("{missing}", None, 8),
        ("{missing}", None, 9),
        ("literal", None, 6),
        ("literal", None, 7),
        ("{a}{b}", Some("x"), 0),
        ("} {later}", Some("ok"), 10),
        ("x{later}", Some("ok"), 0),
        ("{early}{", Some("x"), 1),
        ("{early}{", Some("x"), 0),
        ("{a}", Some("x"), usize::MAX),
        ("{x}", Some(""), 0),
    ] {
        interpolation(text, v, n)
    }
    for s in [
        "",
        "\u{2007}.input\t$k",
        "{a}{x",
        "{/}",
        "{{",
        "}",
        "\0",
        "\\!",
        "{@}",
        "{,}",
        "{ :fn\n}",
        "{#a}",
        "{9}",
        "{_x-y2}",
        "{\u{2000}$x\u{3000}}",
        "{x}, {x}\\{",
        "{x}{.}",
        "{#x:y,@}",
        "{/a,b}",
        "{x@,:y}",
        "{x,@}",
        "{x@,}",
        "{x @}",
        "{x y}",
        "{-a}",
        "{x-}",
        "{a0}",
        "{A9}",
        "{_}",
        "{aZz}",
        "{A}",
        "{Z}",
        "{[}",
        "{`}",
        "{a/}",
        "{a:}",
        "{a@}",
        "{x}{bad name}{ignored}",
        "{$}",
        "{}",
        "\u{a0}.x {",
        "\\",
        "{x}\u{2007}.key",
        "{\u{85}x\u{a0}}",
        "{x\u{200b}}",
    ] {
        interpolation(s, None, 30);
    }
    // Include every Unicode White_Space code point and its immediate neighbors.
    for code in [
        9, 13, 32, 133, 160, 5760, 8192, 8202, 8232, 8233, 8239, 8287, 12288,
    ] {
        for cp in [code - 1, code, code + 1] {
            let space = char::from_u32(cp).unwrap();
            interpolation(&format!("{{{space}x{space}}}"), Some("ok"), 2);
        }
    }
    let mut seed = 417u32;
    for i in 0..32 {
        let mut s = String::new();
        for _ in 0..i % 15 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(b"x{0}$:_ \\y"[(seed >> 16) as usize % 10] as char);
        }
        interpolation(&s, Some("x"), i % 7);
    }
    for (a, b) in [
        ("de-u-ca-gregory", "en-US-u-hc-h12"),
        ("de-u-hc-h12", "en-US-u-hc-h23"),
        ("de", "en-US-u-rg-gbzzzz-hc-h23"),
        ("de", "de-DE-u-hc-h11"),
        ("de", "en-U-hc-h12"),
        ("en-u-hc-h23", "zh-u-hc-h12"),
        ("", "-u-hc-h23"),
        ("x", "-u-"),
    ] {
        let mut x = input(a);
        string(&mut x, b);
        vector(5, &x, format_tag(a, b).as_bytes());
    }
    for i in 0..16 {
        let mut b = PlanBuilder::new(0, 1);
        let ty = b.primitive(TypeKind::String);
        let c = b.constant(&Value::str("en"));
        let l = b.slot("#locale", ty, c);
        let f = b.slot("#format", ty, c);
        if i != 0 && i != 1 {
            b.set_locale(l)
        }
        if i != 0 && i != 3 && i != 14 {
            b.set_format(if i == 4 { l } else { f })
        }
        if i > 0 && i != 2 {
            b.locale(
                "en",
                false,
                if i == 14 { "" } else { "fmt" },
                &[("a", "base"), ("b", "hi {who}")],
            );
            let name = match i {
                5 | 12 | 13 | 15 => "EN",
                6 => "",
                _ => "zh-Hant",
            };
            let texts = match i {
                7 | 12 | 13 | 15 => vec![("a", "{")],
                8 => vec![("b", ""), ("a", "")],
                9 => vec![("a", ""), ("a", "")],
                _ => vec![("a", "译")],
            };
            b.locale(
                name,
                false,
                if matches!(i, 10 | 13 | 14) {
                    ""
                } else {
                    "fmt2"
                },
                &texts,
            );
            b.locale("de-u-hc-h12", false, if i == 14 { "" } else { "fmt3" }, &[]);
        }
        if i == 15 {
            b.set_format(l);
        }
        let p = b.plan();
        let mut result = vec![];
        match p.validate() {
            Ok(()) => {}
            Err(PlanError::BadReference { table, row, field }) => {
                result.push(1 + BAD.iter().position(|v| *v == (table, field)).unwrap() as u8);
                word(&mut result, row as usize)
            }
            e => panic!("{e:?}"),
        }
        vector(6, &validation(p), &result);
        if !matches!(i, 0 | 11 | 14) {
            continue;
        }
        for locale in [
            "zh-HANT-tw",
            "zh-Hant",
            "de-u-hc-h12",
            "de-u-hc-h12 h23",
            "en H12",
            "en h12",
            "en h23",
            "en ",
            "en h23 more",
            "ZH-HANT",
            "zh-Hant-x-y",
            "-",
            "",
            "e",
            "zh-Han",
            "en",
            "absent",
        ] {
            let mut x = tables(p);
            string(&mut x, locale);
            let idx = |name: Option<&str>| {
                name.map_or(u32::MAX, |v| {
                    u32::try_from(p.locales.iter().position(|r| p.str(r.name) == v).unwrap())
                        .unwrap()
                })
            };
            vector(7, &x, &idx(p.resolve_locale(locale)).to_le_bytes());
            let mut out = vec![];
            if let Some((fmt, cycle)) = p.format_data(locale) {
                word(
                    &mut out,
                    p.locales
                        .iter()
                        .position(|r| p.str(r.format) == fmt)
                        .unwrap(),
                );
                out.push(cycle.map_or(0, |c| c[1..].parse().unwrap()));
            } else {
                out.extend(u32::MAX.to_le_bytes())
            }
            vector(9, &x, &out);
            for key in ["", "a", "aa", "b", "z"] {
                let mut y = x.clone();
                string(&mut y, key);
                let n = p.localized(locale, key).map_or(u32::MAX, |v| {
                    u32::try_from(p.texts.iter().position(|r| p.str(r.text) == v).unwrap()).unwrap()
                });
                vector(8, &y, &n.to_le_bytes());
            }
        }
    }
}

fn slot_edges() {
    let mut b = PlanBuilder::new(0, 0);
    let ty = b.primitive(TypeKind::String);
    let bad = b.primitive(TypeKind::Number);
    let init = b.constant(&Value::str("en"));
    let l = b.slot("locale", ty, init);
    let f = b.slot("format", ty, init);
    b.set_locale(l);
    b.set_format(f);
    b.locale("en", false, "date", &[]);
    let unit = b.constant(&Value::Unit);
    let (_, arms) = b.region(exact_plan::RegionKind::Each, None, None, 0, unit, unit, 1);
    let base = b.finish().unwrap();
    for i in 0..7 {
        let mut p = base.clone();
        match i {
            0 => p.slots[0].ty = bad,
            1 => p.slots[1].ty = bad,
            2 => p.slots[0].owner = Some(arms[0]),
            3 => p.slots[1].owner = Some(arms[0]),
            4 => p.slots[1].persist = true,
            5 => p.slots[1].late = true,
            _ => p.locales.clear(),
        }
        let mut result = vec![];
        match p.validate() {
            Err(PlanError::BadReference { table, row, field }) => {
                result.push(1 + BAD.iter().position(|v| *v == (table, field)).unwrap() as u8);
                word(&mut result, row as usize)
            }
            e => panic!("{e:?}"),
        }
        vector(6, &validation(&p), &result);
    }
}

// The borrowed PlanBuilder view is observable before validation. Ask the
// pinned library which duplicate it selects and which unsorted keys it misses.
fn unvalidated_tables() {
    for keys in ["cabad", "aabbb", "bbbb", "baba", "ba", "b", ""] {
        let rows: Vec<_> = keys
            .as_bytes()
            .iter()
            .enumerate()
            .map(|(i, c)| {
                (
                    match c {
                        b'a' => "a",
                        b'b' => "b",
                        b'c' => "c",
                        _ => "d",
                    },
                    ["C", "A", "B", "A2", "D"][i],
                )
            })
            .collect();
        let mut b = PlanBuilder::new(0, 0);
        b.locale("en", false, "", &rows);
        let p = b.plan();
        for locale in ["en", "absent"] {
            for key in ["b", "a", "c", "d", "e", ""] {
                let mut x = tables(p);
                string(&mut x, locale);
                string(&mut x, key);
                let index = p.localized(locale, key).map_or(u32::MAX, |v| {
                    u32::try_from(rows.iter().position(|r| r.1 == v).unwrap()).unwrap()
                });
                vector(8, &x, &index.to_le_bytes());
            }
        }
    }
}

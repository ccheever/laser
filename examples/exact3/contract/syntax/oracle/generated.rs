use original::grammar_table as gt;
use std::fmt::Write;
use std::sync::atomic::Ordering;

fn draw(state: &mut u32) -> usize {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state as usize
}
fn choose<'a>(state: &mut u32, parts: &[&'a str]) -> &'a str {
    parts[draw(state) % parts.len()]
}
fn sample(i: usize, state: &mut u32, s: &mut String) {
    const PARTS: &[&str] = &[
        "a",
        "00",
        "1",
        "1.2",
        "3e-4",
        "e+",
        ".",
        "10px",
        "2ms",
        "%",
        "/",
        "//",
        "// a\n",
        "/-",
        "#afa",
        "#",
        "-",
        "=",
        ">=",
        "!=",
        "??",
        "?.",
        "===",
        "[",
        "]",
        "{",
        "}",
        "(",
        ")",
        "{a: 1}",
        ",",
        "\\",
        "\x60",
        "$\x7b",
        "$\x7bx}",
        "\"",
        "\"a\\n\"",
        "\\u{1f642}",
        "\\uD800",
        "é",
        "🙂",
        "一",
        "\u{feff}",
        "\0",
        "\r",
        "\n",
        "\r\n",
        "\t",
        " ",
        "  ",
        "--x=",
        "-exact-a=",
        " --a=\"b\"",
        "component",
        "view",
        "text",
        "let",
    ];
    s.clear();
    if i < 256 {
        s.push(char::from(i as u8));
        return;
    }
    let n = 1 + draw(state) % 14;
    match i % 16 {
        0 => s.push_str("component App\n  view\n    row "),
        1 => s.push_str("\x60head $\x7b"),
        2 => s.push_str("x\n  a=1\n  b="),
        3 => s.push_str("// comment\r\n\t"),
        4 => s.push_str("x(foo: ["),
        5 => write!(s, "{}.{}e{} ", draw(state), draw(state), draw(state) % 620).unwrap(),
        6 => s.push_str("\"\\u{"),
        7 => s.push_str("/- "),
        _ => (),
    }
    for _ in 0..n {
        s.push_str(choose(state, PARTS));
    }
    match i % 16 {
        1 => s.push_str("}\x60"),
        4 => s.push_str("])"),
        6 => s.push_str("}\""),
        _ => (),
    }
    if i % 8192 == 0 {
        let term = choose(
            state,
            &[
                "\x60$\x7b",
                "(\n",
                "\\u{10ffff}",
                "  x=1\n",
                "a",
                "9",
                "\t!\n",
            ],
        );
        s.push_str(&term.repeat(256));
    }
}

// A Rust &str cannot carry invalid UTF-8. Match validation and the first
// invalid offset before either scanner may publish a prefix.
fn invalid(i: usize, state: &mut u32) {
    let mut b = [b'x'; 16];
    let pos = draw(state) % 10;
    b[pos] = (i & 255) as u8;
    b[pos + 1] = draw(state) as u8;
    b[pos + 2] = 0xff;
    let at = std::str::from_utf8(&b).unwrap_err().valid_up_to() as u32;
    let a = syntax_ffi::cs_scan_raw(&b, &mut [], &mut []).unwrap();
    let t =
        syntax_ffi::cs_lex(&b, 1, 1, 0, 2, &mut [], &mut [], &mut [], &mut [], &mut []).unwrap();
    assert_eq!((a.status, a.progress, a.count), (1, at, 0), "raw {i} {b:?}");
    assert_eq!(
        (t.status, t.progress, t.count, t.errors),
        (1, at, 0, 0),
        "tokens {i} {b:?}"
    );
}
fn main() {
    let arg: Vec<_> = std::env::args().collect();
    let n: usize = arg[1].parse().unwrap();
    let skip: usize = arg[2].parse().unwrap();
    syntax_ffi::OMIT.store(skip, Ordering::Relaxed);
    let mut state = 0x9ac40751u32;
    let (mut original, mut installed) = (Vec::new(), Vec::new());
    let mut refused = 0;
    let mut messages = 0;
    let (mut s, mut unit) = (String::new(), String::new());
    for i in 0..n {
        sample(i, &mut state, &mut s);
        let origin = [
            1 + draw(&mut state) as u32 % 10000,
            1 + draw(&mut state) as u32 % 200,
            draw(&mut state) as u32,
        ];
        let key = match i % 5 {
            0 => choose(&mut state, gt::KNOWN_UNITS),
            1 => choose(&mut state, gt::TOP_LEVEL_KEYWORDS),
            2 => "selectionchange",
            3 => choose(&mut state, gt::KEYWORDS),
            _ => s.as_str(),
        };
        unit.clear();
        // split_unit_number takes numeric or ASCII unit candidates only.
        match i % 4 {
            0 => write!(
                unit,
                "{}{}",
                draw(&mut state),
                choose(&mut state, gt::KNOWN_UNITS)
            )
            .unwrap(),
            1 => write!(
                unit,
                "{}x{}=",
                choose(&mut state, &["-webkit-", "--", "-apple-", "-exact-"]),
                draw(&mut state)
            )
            .unwrap(),
            2 => write!(unit, "1.{}zzz", draw(&mut state)).unwrap(),
            _ => unit.push_str(choose(&mut state, &["", "0", "px", "1.0", "42em", "--p"])),
        }
        let esc = if i % 3 == 0 {
            s.as_str()
        } else {
            choose(
                &mut state,
                &[
                    "u{10FFFF}",
                    "u{110000}",
                    "uD800",
                    "u{0}",
                    "u{}",
                    "u0000",
                    "u{1f642}",
                    "n",
                    "t",
                    "$",
                    "\\",
                    "\x60",
                    "\"",
                    "é",
                    "",
                ],
            )
        };
        let count = original::lex_observe::observe(&s, origin, &unit, key, esc, &mut original);
        let got = installed::lex_observe::observe(&s, origin, &unit, key, esc, &mut installed);
        if i == 0 {
            original::lex_observe::projection(&mut original);
            installed::lex_observe::projection(&mut installed);
        }
        if count != got || original != installed {
            let at = original
                .iter()
                .zip(&installed)
                .position(|(a, b)| a != b)
                .unwrap_or(original.len().min(installed.len()));
            let near = |v: &Vec<u8>| v[at.saturating_sub(12)..v.len().min(at + 20)].to_vec();
            panic!(
                "different input {i} source={s:?} origin={origin:?} unit={unit:?} key={key:?} escape={esc:?} byte={at} stock={:?} installed={:?}",
                near(&original),
                near(&installed)
            );
        }
        messages += count;
        refused += usize::from(count > 0);
        if skip == 0 {
            invalid(i, &mut state);
        } else {
            // Preserve the same lexical sequence as the control.
            draw(&mut state);
            draw(&mut state);
        }
    }
    println!("{n} lexical comparisons, {refused} refusals, {messages} diagnostics");
    if skip == 0 {
        println!("{n} malformed byte comparisons");
    }
}

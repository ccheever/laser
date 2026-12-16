use crate::ses_bindings as k;
use contract_syntax::Span;
use exact_plan::Opcode;
use std::ops::Range;
mod original {
    use super::*;
    include!("edit_private.rs");
    include!("stock_instruction.rs");

    pub fn header(text: &str, head: Span, last: u32) -> Option<Span> {
        header_end(text, head, last)
    }
    pub fn instruction(code: &[u8]) -> Option<[u64; 6]> {
        single_value(code).map(|ins| {
            [
                ins.pc as u64,
                ins.op as u64,
                ins.args[0],
                ins.args[1],
                ins.args[2],
                ins.number.to_bits(),
            ]
        })
    }
}
include!("header_probe.rs");
fn next(seed: &mut u64) -> usize {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 19) as usize
}

pub fn compare() -> (usize, usize) {
    let parts = [
        "",
        " ",
        "gap=",
        "12",
        "-1.0",
        "é",
        "x",
        " / ",
        "opaCity",
        " : ",
        "{}",
        "{",
        ":",
        " ",
        "\r\n",
        "\n",
        "\t",
        "   ",
        " // comment",
        "\x00",
        "猫",
        "column",
        " text ",
        " \"a\" ",
        " \"unterminated",
        " \"a\\\"b\" ",
        "(",
        ")",
        " [ ",
        "] ",
        ", ",
        " == ",
        " testId=",
        " \"{\":",
        " \u{2028}",
        " \u{a0}",
        " \n  x",
    ];
    let mut seed = 0x8dd3_a441_670a_u64;
    let mut rejected = 0;
    let mut count = 0;
    for i in 0..1_000_000 {
        let mut text = String::new();
        if i % 2 == 0 {
            text.push_str("column")
        }
        if i % 8192 == 0 {
            text.push_str(&" (".repeat(160));
        }
        for _ in 0..next(&mut seed) % 14 {
            text.push_str(parts[next(&mut seed) % parts.len()]);
        }
        let line = 1 + (next(&mut seed) % 2) as u32;
        let col = 1 + (next(&mut seed) % 3) as u32;
        let head = Span::at(
            line,
            col,
            col + (next(&mut seed) % 8) as u32,
            (i % 3) as u32,
        );
        let last = 1 + (next(&mut seed) % 4) as u32;
        let want = original::header(&text, head, last);
        assert_eq!(
            header_end(&text, head, last),
            want,
            "header {i} {text:?} {head:?} last={last}"
        );
        let mut code = Vec::with_capacity(24);
        code.push(i as u8);
        for _ in 0..next(&mut seed) % 18 {
            code.push(next(&mut seed) as u8);
        }
        if i % 3 != 0 {
            code.push(Opcode::Return as u8)
        }
        let answer = original::instruction(&code);
        let mut dst = [77; 6];
        let got = k::ses_edit_single(&code, &mut dst).unwrap();
        assert_eq!(got.then_some(dst), answer, "code {i} {code:?}");
        if !got {
            assert_eq!(dst, [77; 6]);
            rejected += 1;
        }
        decisions(i, &mut seed);
        count += 1;
    }
    (count, rejected)
}

fn fragment(seed: &mut u64) -> String {
    let chunks = [
        "",
        "x",
        "y",
        ".",
        "..",
        "/",
        "//",
        "./",
        "\n",
        "\0",
        "猫",
        "é",
        "a: /",
        "\u{301}",
        "\u{2028}",
        ": ",
        "app",
        "\"",
        "`",
        "\t",
        "is unreadable: ",
    ];
    let mut s = String::new();
    for _ in 0..next(seed) % 7 {
        s.push_str(chunks[next(seed) % chunks.len()]);
    }
    s
}

fn decisions(i: usize, seed: &mut u64) {
    use contract_syntax::{Expr, TemplatePart};
    use exact_session::edit as stock;
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};
    let pos = Span::point(2, 1);
    let id = fragment(seed);
    let prefix = fragment(seed);
    let suffix = fragment(seed);
    let mut expr = match i % 4 {
        0 => Expr::Str(id.clone(), pos),
        1 => Expr::Str(prefix.clone(), pos),
        2 => Expr::Template(
            vec![
                TemplatePart::Text(prefix.clone()),
                TemplatePart::Expr(Expr::Number(0., pos)),
                TemplatePart::Text(suffix.clone()),
            ],
            pos,
        ),
        _ => Expr::Number(0., pos),
    };
    for _ in 0..next(seed) % 4 {
        let other = Box::new(Expr::Str(fragment(seed), pos));
        let cond = Box::new(Expr::Str(id.clone(), pos));
        expr = if next(seed) % 2 == 0 {
            Expr::Ternary(cond, Box::new(expr), other, pos)
        } else {
            Expr::Ternary(cond, other, Box::new(expr), pos)
        };
    }
    super::choice::check_generated(&expr, &id, i);

    let app = Path::new("/missing-ses/app/./");
    let host = [None, Some("web"), Some("")][i % 3];
    let mut raw = match next(seed) % 4 {
        0 => b"/missing-ses/app/".to_vec(),
        1 => b"/missing-ses/".to_vec(),
        2 => b"/".to_vec(),
        _ => vec![],
    };
    raw.extend_from_slice(prefix.as_bytes());
    if i % 7 == 0 {
        raw.push(i as u8);
    }
    let path = Path::new(OsStr::from_bytes(&raw));
    let reason = &suffix;
    let actual = super::compiler::input_refusal(app, host, path, reason);
    assert_eq!(
        actual,
        stock::input_refusal(app, host, path, reason),
        "path {i} {raw:?} {host:?}"
    );
    let tag = [
        "forma-unreadable",
        "contract-use-unreadable",
        "contract-unreadable",
        "lower-font-unreadable",
        "other",
    ][i % 5];
    let message = match next(seed) % 5 {
        0 => format!("file: /missing-ses/app/{prefix}: {reason}"),
        1 => format!("font `{prefix}` \t is unreadable: {reason}"),
        2 => format!("design `{prefix}`: {reason}"),
        3 => format!("{prefix}: {reason}"),
        _ => id.clone(),
    };
    let err = contract::CompileError {
        id: tag.to_owned(),
        pass: "generated",
        span: pos,
        message,
        file: (next(seed) % 2 == 0).then(|| path.into()),
        related: (0..next(seed) % 4)
            .map(|_| contract::RelatedLocation {
                span: pos,
                note: String::new(),
                file: (next(seed) % 2 == 0).then(|| fragment(seed).into()),
            })
            .collect(),
    };
    let actual = super::compiler::compile_refusal(err.clone(), app, host);
    assert_eq!(
        actual,
        stock::compile_refusal(err.clone(), app, host),
        "error {i} {err:?} {host:?}"
    );
}

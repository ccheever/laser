//! Private module access uses the verbatim lex module and Diagnostic definition.
#![allow(dead_code)]
include!("inputs/diagnostic.rs");
#[path = "../src/lex.rs"]
mod lex;
use std::{collections::BTreeSet, fs, path::Path};

fn word(row: &mut Vec<u8>, value: usize) {
    row.extend_from_slice(&u32::try_from(value).unwrap().to_le_bytes());
}
fn text(row: &mut Vec<u8>, value: &str) {
    word(row, value.len());
    row.extend_from_slice(value.as_bytes());
}

fn emit(s: &str, sep: char) {
    let mut row = vec![];
    text(&mut row, s);
    word(&mut row, lex::is_ident(s) as usize);
    word(&mut row, lex::split_comment(s).0.len());
    word(&mut row, sep as usize);
    let cut = lex::split_top(s, sep)
        .map(|(a, b)| a.len() as u64 | (((s.len()-b.len()) as u64) << 32))
        .unwrap_or(u64::MAX-1);
    row.extend_from_slice(&cut.to_le_bytes());
    let words = lex::words(s);
    word(&mut row, words.len());
    for (at, w) in words {
        word(&mut row, at);
        word(&mut row, at + w.len());
    }
    let (lines, errors) = lex::lines(s);
    let offsets: Vec<_> = std::iter::once(0)
        .chain(s.match_indices('\n').map(|(i, _)| i+1)).collect();
    let mut rows = vec![];
    for line in lines {
        let at = offsets[line.line as usize-1]+line.indent;
        assert_eq!(&s[at..at+line.text.len()], line.text);
        rows.push([0, at, at+line.text.len(), line.indent, line.line as usize, line.col as usize]);
    }
    for err in errors {
        assert_eq!(err.id, "forma-indent");
        assert_eq!(err.message, "indent with spaces, as Contract does");
        rows.push([1, 0, 0, 0, err.line as usize, err.col as usize]);
    }
    rows.sort_by_key(|r| r[4]);
    word(&mut row, rows.len());
    for line in rows {
        for v in line {
            word(&mut row, v);
        }
    }
    let decoded = lex::unquote(s);
    word(&mut row, decoded.is_err() as usize);
    text(&mut row, &decoded.unwrap_or_else(|e| e));
    text(&mut row, &lex::tight_equals(s));
    // Callback answers influence whether a subsequent apostrophe opens.
    let mut requests = vec![];
    let rewritten = lex::rewrite_names(s, |w| {
        let at = w.as_ptr() as usize - s.as_ptr() as usize;
        let answer = match w {
            "id" => Some("x.y"),
            "gap" => Some(" "),
            "skip" => Some(""),
            "hex" => Some("#"),
            _ => None,
        };
        requests.push((at, w.len(), answer.map(String::from)));
        answer.map(String::from)
    });
    word(&mut row, requests.len());
    for (at, n, answer) in requests {
        word(&mut row, at);
        word(&mut row, at+n);
        text(&mut row, answer.as_deref().unwrap_or(&s[at..at+n]));
    }
    text(&mut row, &rewritten);
    for b in row { print!("{b:02x}"); }
    println!();
}
fn main() {
    let mut inputs: BTreeSet<String> = include!("inputs/lex_cases.rs");
    for folder in ["tests/corpus", "tests/fmt", "tests/reference/apps/theme-fixture"] {
        for source in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(folder)).unwrap() {
            let path = source.unwrap().path();
            if path.extension().is_some_and(|s| s == "forma") {
                for line in fs::read_to_string(path).unwrap().lines() {
                    inputs.insert(line.to_string());
                }
            }
        }
    }
    for s in ["", "a", "_", "a.b", "a0", "1", "(", ") //", "a // b\r\n  b=2\n  \tx\n\n",
        "  \t\n   //\n//\r\n   a\u{2003}\r\n", "id(gap) #id id gap'hi there' id",
        "id = 'id // id' //end", "People's id", "id= \"a\\\"=b\"", "a =  =  b  ",
        "b=a\u{3000} = \u{a0}c", "id, '  ', \"ö\"", "skip'id' hex'abc' ",
        "\"x\\\"", "\"\\é\"", "\"\\`\\$\\\\\\t\"", "x\u{85}\u{2028}", "\tfoo\n\ta",
        "z(a, b) = x", "id('ñ 🟡', x) // ok", "é\u{2002}'a // b' // c"] {
        inputs.insert(s.to_string());
    }
    let mut seed = 17u32;
    let choices: Vec<char> = "id0-_.x=()' \"\\\t\n:/,#é💡\u{202f}".chars().collect();
    for n in 0..80 {
        let mut s = String::new();
        for _ in 0..n%41 {
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            s.push(choices[seed as usize % choices.len()]);
        }
        inputs.insert(s);
    }
    for s in inputs { emit(&s, '='); }
    for sep in [',', ':', 'é', ' ', ')', '"'] { emit("x('a,b',c)é,b: c", sep); }
}

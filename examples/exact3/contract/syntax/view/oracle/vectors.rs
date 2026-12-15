// Parse harvested sources with the unmodified crate. A projected vector keeps
// the two final real tokens when available and all following layout tokens.
use contract_syntax::{Lexer, TokenKind::*, parse_source_partial_raw};
use std::collections::BTreeSet;
fn main() {
    let buf = std::fs::read("inputs.bin").unwrap();
    let mut b = &buf[..];
    let mut cases = BTreeSet::new();
    let mut samples = 0;
    while !b.is_empty() {
        let n = u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
        let sid = u32::from_le_bytes(b[12..16].try_into().unwrap());
        let src = std::str::from_utf8(&b[16..16 + n]).unwrap();
        b = &b[16 + n..];
        let Ok(file) = parse_source_partial_raw(src, sid) else {
            continue;
        };
        let Ok(ts) = Lexer::tokenize_at(src, contract_syntax::Span::at(1, 1, 1, sid)) else {
            continue;
        };
        let kinds: Vec<u8> = ts
            .iter()
            .map(|t| match t.kind {
                Ident(_) => 0,
                Number(_) => 1,
                Unit(..) => 2,
                Str(_) => 3,
                Template(_) => 4,
                Punct(_) => 5,
                Newline => 6,
                Indent => 7,
                Dedent => 8,
                Eof => 9,
            })
            .collect();
        for end in file.names.extents.values() {
            let Some(i) = ts.iter().position(|t| t.span == *end) else {
                continue;
            };
            if kinds[i] >= 6 {
                continue;
            }
            let start = i.saturating_sub(1);
            let mut j = i + 1;
            while j < ts.len() && kinds[j] >= 6 {
                j += 1
            }
            cases.insert((kinds[start..j].to_vec(), i - start));
            samples += 1;
        }
    }
    eprintln!("{samples} extents, {} distinct suffixes", cases.len());
    for (v, end) in cases {
        println!(
            "{} {end}",
            v.iter().map(|x| char::from(b'0' + x)).collect::<String>()
        );
    }
}

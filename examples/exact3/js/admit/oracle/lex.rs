use exact_js_admit::*;

#[allow(dead_code)]
mod reference;
mod k {
    include!(concat!(env!("TMPDIR"), "/lexabi/admit.rs"));
}
use reference::TokKind::*;
fn scan(s: &str) -> (u32, Vec<u32>, Vec<u8>) {
    let mut t = vec![0; 18 * s.len() + 36];
    let mut b = vec![0; s.len()];
    let n = k::ja_lex_probe(s.as_bytes(), &mut t, &mut b).unwrap();
    (n, t, b)
}
fn main() {
    let mut count = 0;
    for s in include_bytes!(concat!(env!("TMPDIR"), "/cases")).split(|x| *x == 0xff) {
        let s = std::str::from_utf8(s).unwrap();
        count += 1;
        let (n, t, b) = scan(s);
        let r = reference::tokenize(s);
        if let Err(err) = r {
            assert_eq!(n, u32::MAX, "{s:?}");
            assert_eq!(
                &t[1..4],
                &[err.line as u32, err.byte_start as u32, err.byte_end as u32],
                "{s:?}"
            );
            continue;
        }
        let ts = r.unwrap();
        assert_eq!(n as usize, ts.len(), "{s:?}");
        for (tok, row) in ts.iter().zip(t.chunks_exact(9)) {
            let tag = match &tok.kind {
                Str(x) | Ident(x) => {
                    assert_eq!(x.as_bytes(), &b[row[4] as usize..row[5] as usize], "{s:?}");
                    if matches!(tok.kind, Str(_)) {
                        128
                    } else {
                        256
                    }
                }
                Num => 129,
                Regex => 130,
                LParen => 40,
                RParen => 41,
                ControlRParen => 131,
                LBrace => 123,
                RBrace => 125,
                LBracket => 91,
                RBracket => 93,
                Dot => 46,
                OptDot => 132,
                PostfixUpdate => 133,
                PrefixUpdate => 134,
                TemplateStart => 135,
                TemplateExprStart => 136,
                TemplateExprEnd => 137,
                TemplateEnd => 138,
                Other(c) => *c as u32,
            };
            assert_eq!(row[0].min(256), tag, "{s:?}");
            assert_eq!(
                &row[1..4],
                &[tok.line as u32, tok.start as u32, tok.end as u32],
                "{s:?}"
            );
        }
    }
    println!("{count} token streams or errors matched");
}

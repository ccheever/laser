// Both scratch crates use the same observer. Compare all fields, including
// the private raw token index, and preserve the original numeric bits.
use crate::{Lexer, Span, Token, TokenKind, TypeExpr, grammar_table as gt, lex_raw, lexer};
use std::io::Write;

fn word(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn text(out: &mut Vec<u8>, v: &str) {
    word(out, v.len().try_into().unwrap());
    out.extend_from_slice(v.as_bytes());
}
fn span(out: &mut Vec<u8>, s: Span) {
    for v in [s.line, s.col, s.end_col, s.source_id] {
        word(out, v);
    }
}
fn tokens(out: &mut Vec<u8>, rows: Vec<Token>) {
    word(out, rows.len() as u32);
    for t in rows {
        span(out, t.span);
        word(out, t.raw_idx.unwrap_or(u32::MAX));
        use TokenKind::*;
        match t.kind {
            Ident(s) => {
                out.push(0);
                text(out, &s)
            }
            Number(n) => {
                out.push(1);
                out.extend_from_slice(&n.to_bits().to_le_bytes())
            }
            Unit(n, u) => {
                out.push(2);
                out.extend_from_slice(&n.to_bits().to_le_bytes());
                text(out, u)
            }
            Str(s) => {
                out.push(3);
                text(out, &s)
            }
            Template(s) => {
                out.push(4);
                text(out, &s)
            }
            Punct(s) => {
                out.push(5);
                text(out, s)
            }
            Newline => out.push(6),
            Indent => out.push(7),
            Dedent => out.push(8),
            Eof => out.push(9),
        }
    }
}
fn errors(out: &mut Vec<u8>, rows: Vec<lexer::LexError>) {
    word(out, rows.len() as u32);
    for e in rows {
        span(out, e.span);
        text(out, e.id);
        text(out, &e.message);
    }
}
fn raw(out: &mut Vec<u8>, s: &str, rows: Vec<lex_raw::RawToken>) {
    word(out, rows.len() as u32);
    for r in rows {
        out.push(r.kind as u8);
        for v in [r.start, r.end, r.line, r.col] {
            word(out, v);
        }
        out.push(r.is_trivia() as u8);
        text(out, r.text(s));
    }
}
fn first(out: &mut Vec<u8>, result: Result<Vec<Token>, lexer::LexError>) {
    match result {
        Ok(v) => {
            out.push(0);
            tokens(out, v)
        }
        Err(e) => {
            out.push(1);
            errors(out, vec![e])
        }
    }
}
/// Observe the public and recovery entry points on one generated source.
pub fn observe(
    s: &str,
    origin: [u32; 3],
    unit: &str,
    key: &str,
    esc: &str,
    out: &mut Vec<u8>,
) -> usize {
    out.clear();
    let [line, col, id] = origin;
    let at = Span::at(line, col, col, id);
    raw(out, s, lex_raw::scan_raw(s));
    first(out, Lexer::tokenize(s, line));
    first(out, Lexer::tokenize_at(s, at));
    match Lexer::tokenize_all(s, at) {
        Ok(v) => {
            out.push(0);
            tokens(out, v)
        }
        Err(e) => {
            out.push(1);
            errors(out, e)
        }
    }
    let (t, r, e) = Lexer::tokenize_with_raw(s, at);
    tokens(out, t);
    raw(out, s, r);
    errors(out, e);
    let (t, e) = Lexer::tokenize_recovering(s, at);
    let count = e.len();
    tokens(out, t);
    errors(out, e);
    let quoted = format!("\x60{s}");
    let prefixed = format!("a{unit}");
    write!(
        out,
        "{:?}",
        (
            lexer::template_literal_end(&quoted, 0),
            lexer::template_expr_end(s),
            lexer::escape(esc),
            lex_raw::vendor_attr_dashes(&prefixed, 1),
            lex_raw::split_unit_number(unit),
            gt::known_unit_static(key),
            gt::is_known_unit(key),
            gt::is_top_level_keyword(key),
            crate::typed_event(key, Some("iframe")),
        )
    )
    .unwrap();
    count
}
/// Exercise the remaining lexical adapter calls in the skip experiment.
pub fn projection(out: &mut Vec<u8>) {
    let a = Span::at(2, 3, 4, 5);
    span(out, a.token());
    write!(
        out,
        "{a:?} {a} {:?} {}",
        a.cmp(&Span::point(1, 1)),
        TypeExpr::Named("Item".into(), a)
    )
    .unwrap();
}

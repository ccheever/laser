use contract_syntax::{lexer::{Lexer, TokenKind}, Span};
fn esc(s: &str) -> String { s.chars().flat_map(|c| match c { '"' => "\\\"".chars().collect::<Vec<_>>(), '\\' => "\\\\".chars().collect(), '\n' => "\\n".chars().collect(), '\t' => "\\t".chars().collect(), c => vec![c] }).collect() }
fn main() {
    use std::io::Write;
    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::with_capacity(1 << 20, stdout.lock());
    let path = std::env::args().nth(1).expect("file");
    let src = std::fs::read_to_string(&path).unwrap();
    match Lexer::tokenize_all(&src, Span::point(1, 1)) {
        Ok(tokens) => for t in tokens {
            let kind = match &t.kind {
                TokenKind::Ident(s) => format!("{{\"ident\":\"{}\"}}", esc(s)),
                TokenKind::Number(n) => format!("{{\"number\":{}}}", n),
                TokenKind::Str(s) => format!("{{\"str\":\"{}\"}}", esc(s)),
                TokenKind::Template(s) => format!("{{\"template\":\"{}\"}}", esc(s)),
                TokenKind::Punct(p) => format!("{{\"punct\":\"{}\"}}", esc(p)),
                TokenKind::Newline => "\"newline\"".into(), TokenKind::Indent => "\"indent\"".into(),
                TokenKind::Dedent => "\"dedent\"".into(), TokenKind::Eof => "\"eof\"".into(),
            };
            writeln!(out, "{{\"token\":{},\"line\":{},\"col\":{},\"end_col\":{}}}", kind, t.span.line, t.span.col, t.span.end_col).unwrap();
        },
        Err(errors) => for e in errors {
            writeln!(out, "{{\"error\":\"{}\",\"message\":\"{}\",\"line\":{},\"col\":{}}}", e.id, esc(&e.message), e.span.line, e.span.col).unwrap();
        },
    }
}

use exact_lexer::{tokenize_all, TokenKind};
use std::fmt::Write as _;
use std::io::{self, Write};

fn quoted(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if c < ' ' => {
                write!(out, "\\u{:04x}", c as u32).unwrap();
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: exact_lexer <input-file>")?;
    let src = std::fs::read_to_string(path)?;
    let stdout = io::stdout();
    let mut output = io::BufWriter::new(stdout.lock());
    let mut row = String::new();
    match tokenize_all(&src) {
        Ok(tokens) => {
            for token in tokens {
                row.clear();
                row.push_str("{\"token\":");
                match &token.kind {
                    TokenKind::Number(n) => {
                        write!(row, "{{\"number\":{n}}}")?;
                    }
                    TokenKind::Ident(s)
                    | TokenKind::Str(s)
                    | TokenKind::Template(s)
                    | TokenKind::Punct(s) => {
                        let key = match &token.kind {
                            TokenKind::Ident(_) => "ident",
                            TokenKind::Str(_) => "str",
                            TokenKind::Template(_) => "template",
                            _ => "punct",
                        };
                        write!(row, "{{\"{key}\":")?;
                        quoted(&mut row, s);
                        row.push('}');
                    }
                    kind => quoted(
                        &mut row,
                        match kind {
                            TokenKind::Newline => "newline",
                            TokenKind::Indent => "indent",
                            TokenKind::Dedent => "dedent",
                            TokenKind::Eof => "eof",
                            _ => unreachable!(),
                        },
                    ),
                }
                writeln!(
                    row,
                    ",\"line\":{},\"col\":{},\"end_col\":{}}}",
                    token.line, token.col, token.end_col
                )?;
                output.write_all(row.as_bytes())?;
            }
        }
        Err(errors) => {
            for error in errors {
                row.clear();
                row.push_str("{\"error\":");
                quoted(&mut row, &error.id);
                row.push_str(",\"message\":");
                quoted(&mut row, &error.message);
                writeln!(row, ",\"line\":{},\"col\":{}}}", error.line, error.col)?;
                output.write_all(row.as_bytes())?;
            }
        }
    }
    output.flush()?;
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

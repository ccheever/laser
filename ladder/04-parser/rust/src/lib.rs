//! A byte-positioned, indentation-aware lexer for Exact source text, and a
//! parser for one `fn` declaration built on it.

pub mod parser;
pub use parser::{dump, parse_fn, FnDecl, SyntaxError};

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Ident(String),
    Number(f64),
    Str(String),
    Template(String),
    Punct(String),
    Newline,
    Indent,
    Dedent,
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: u32,
    pub col: u32,
    pub end_col: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LexError {
    pub id: String,
    pub message: String,
    pub line: u32,
    pub col: u32,
}

fn token(kind: TokenKind, line: u32, start: usize, end: usize) -> Token {
    Token {
        kind,
        line,
        col: start as u32 + 1,
        end_col: end as u32 + 1,
    }
}

fn error(id: &str, message: impl Into<String>, line: u32, start: usize) -> LexError {
    LexError {
        id: id.into(),
        message: message.into(),
        line,
        col: start as u32 + 1,
    }
}

fn ident_end(bytes: &[u8], mut pos: usize) -> usize {
    while pos < bytes.len() {
        let b = bytes[pos];
        if b.is_ascii_alphanumeric()
            || b == b'_'
            || (b == b'-' && bytes.get(pos + 1).is_some_and(u8::is_ascii_alphabetic))
        {
            pos += 1;
        } else {
            break;
        }
    }
    pos
}

fn vendor_end(text: &str, start: usize) -> Option<usize> {
    let rest = &text[start..];
    let prefix = ["-webkit-", "-apple-", "-exact-"]
        .iter()
        .find(|prefix| rest.starts_with(**prefix))?;
    let bytes = text.as_bytes();
    let name = start + prefix.len();
    if !bytes.get(name).is_some_and(u8::is_ascii_alphabetic) {
        return None;
    }
    let end = ident_end(bytes, name);
    let tail = text[end..].trim_start_matches([' ', '\t']);
    (tail.starts_with('=') && !tail.starts_with("==")).then_some(end)
}

pub(crate) const ESCAPES: &str = r#"a string accepts \n \t \" \\ \` \$"#;

fn string(text: &str, start: usize, line: u32) -> Result<(TokenKind, usize), LexError> {
    let bytes = text.as_bytes();
    let mut pos = start + 1;
    let mut value = String::new();
    let mut segment = pos;
    while pos < bytes.len() {
        match bytes[pos] {
            b'"' => {
                value.push_str(&text[segment..pos]);
                return Ok((TokenKind::Str(value), pos + 1));
            }
            b'\\' => {
                value.push_str(&text[segment..pos]);
                pos += 1;
                let Some(&escaped) = bytes.get(pos) else {
                    return Err(error(
                        "syntax-bad-escape",
                        format!("a `\\` ends the line, escaping nothing; {ESCAPES}"),
                        line,
                        start,
                    ));
                };
                value.push(match escaped {
                    b'n' => '\n',
                    b't' => '\t',
                    b'"' => '"',
                    b'\\' => '\\',
                    b'`' => '`',
                    b'$' => '$',
                    _ => {
                        return Err(error(
                            "syntax-bad-escape",
                            format!(
                                "unknown escape `\\{}`; {ESCAPES}",
                                text[pos..].chars().next().unwrap()
                            ),
                            line,
                            start,
                        ))
                    }
                });
                pos += 1;
                segment = pos;
            }
            _ => pos += 1,
        }
    }
    Err(error(
        "syntax-unterminated-string",
        "string never closes",
        line,
        start,
    ))
}

// Each frame is either template text (None) or an expression's brace depth.
// An explicit stack also handles deeply nested templates without recursion.
/// Scans from `pos` with `frames` open and returns the index of the byte that
/// closes the outermost frame: a template's backtick or a hole's `}`.
pub(crate) fn template_close(
    bytes: &[u8],
    mut pos: usize,
    mut frames: Vec<Option<usize>>,
) -> Option<usize> {
    while pos < bytes.len() {
        let b = bytes[pos];
        if b == b'\\' {
            pos += 2;
            continue;
        }
        let closes = match frames.last_mut()? {
            None => match b {
                b'`' => true,
                b'$' if bytes.get(pos + 1) == Some(&b'{') => {
                    frames.push(Some(1usize));
                    pos += 1;
                    false
                }
                _ => false,
            },
            Some(depth) => match b {
                b'{' => {
                    *depth += 1;
                    false
                }
                b'}' => {
                    *depth -= 1;
                    *depth == 0
                }
                b'`' => {
                    frames.push(None);
                    false
                }
                b'"' => {
                    pos += 1;
                    while pos < bytes.len() && bytes[pos] != b'"' {
                        pos += if bytes[pos] == b'\\' { 2 } else { 1 };
                    }
                    if pos >= bytes.len() {
                        return None;
                    }
                    false
                }
                _ => false,
            },
        };
        if closes {
            frames.pop();
            if frames.is_empty() {
                return Some(pos);
            }
        }
        pos += 1;
    }
    None
}

fn template_end(bytes: &[u8], start: usize) -> Option<usize> {
    template_close(bytes, start + 1, vec![None]).map(|close| close + 1)
}

fn scan(text: &str, start: usize, line: u32) -> Result<(TokenKind, usize), LexError> {
    let bytes = text.as_bytes();
    let b = bytes[start];
    if b.is_ascii_alphabetic() || b == b'_' {
        let end = ident_end(bytes, start);
        return Ok((TokenKind::Ident(text[start..end].into()), end));
    }
    if b == b'-' {
        if let Some(end) = vendor_end(text, start) {
            return Ok((TokenKind::Ident(text[start..end].into()), end));
        }
    }
    if b.is_ascii_digit() {
        let mut end = start + 1;
        while bytes.get(end).is_some_and(u8::is_ascii_digit) {
            end += 1;
        }
        if bytes.get(end) == Some(&b'.') && bytes.get(end + 1).is_some_and(u8::is_ascii_digit) {
            end += 1;
            while bytes.get(end).is_some_and(u8::is_ascii_digit) {
                end += 1;
            }
        }
        let mut exponent = false;
        if matches!(bytes.get(end), Some(b'e' | b'E')) {
            let mut exp_end = end + 1;
            if matches!(bytes.get(exp_end), Some(b'+' | b'-')) {
                exp_end += 1;
            }
            let digits = exp_end;
            while bytes.get(exp_end).is_some_and(u8::is_ascii_digit) {
                exp_end += 1;
            }
            if exp_end > digits {
                end = exp_end;
                exponent = true;
            }
        }
        let raw = &text[start..end];
        let number = raw
            .parse::<f64>()
            .expect("scanner produces a valid float literal");
        if exponent && !number.is_finite() {
            return Err(error(
                "syntax-bad-number",
                format!("`{raw}` is not a number"),
                line,
                start,
            ));
        }
        return Ok((TokenKind::Number(number), end));
    }
    match b {
        b'"' => return string(text, start, line),
        b'`' => {
            return template_end(bytes, start)
                .map(|end| (TokenKind::Template(text[start + 1..end - 1].into()), end))
                .ok_or_else(|| {
                    error(
                        "syntax-unterminated-template",
                        "template string never closes",
                        line,
                        start,
                    )
                });
        }
        b'#' => {
            let mut end = start + 1;
            while bytes.get(end).is_some_and(u8::is_ascii_hexdigit) {
                end += 1;
            }
            if matches!(end - start - 1, 3 | 4 | 6 | 8)
                && !bytes
                    .get(end)
                    .is_some_and(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
            {
                return Ok((TokenKind::Str(text[start..end].into()), end));
            }
            return Err(error("syntax-unexpected-char", "unexpected `#`: a hex color is `#` and 3, 4, 6 or 8 hex digits (`#1f9d62`), and a comment starts with `//`", line, start));
        }
        _ => {}
    }
    let rest = &text[start..];
    let width = if ["==", "!=", "<=", ">=", "&&", "||", "=>"]
        .iter()
        .any(|p| rest.starts_with(p))
    {
        2
    } else if b"(){}[],:?.=+-*/%<>!".contains(&b) {
        1
    } else {
        return Err(error(
            "syntax-unexpected-char",
            format!("unexpected `{}`", rest.chars().next().unwrap()),
            line,
            start,
        ));
    };
    Ok((
        TokenKind::Punct(text[start..start + width].into()),
        start + width,
    ))
}

#[derive(Clone, Copy)]
struct Level {
    indent: usize,
    attributes_only: bool,
}

/// Tokenize all source, returning only refusals if any line fails.
pub fn tokenize_all(src: &str) -> Result<Vec<Token>, Vec<LexError>> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut errors = Vec::new();
    let mut levels = vec![Level {
        indent: 0,
        attributes_only: true,
    }];
    let mut saved_levels = Vec::new();
    let mut depth = 0usize;
    let mut line_count = 0;
    for (index, raw) in src.lines().enumerate() {
        let line = index as u32 + 1;
        line_count = line;
        let text = raw.trim_end();
        let bytes = text.as_bytes();
        let indent = bytes
            .iter()
            .take_while(|&&b| b == b' ' || b == b'\t')
            .count();
        if indent == bytes.len() || text[indent..].starts_with("//") {
            continue;
        }
        if depth > 0 && indent == 0 {
            let end = bytes
                .iter()
                .take_while(|b| b.is_ascii_alphanumeric())
                .count();
            if matches!(
                &text[..end],
                "component" | "font" | "shape" | "style" | "fn" | "test"
            ) {
                depth = 0;
                let (at_line, at_col) = tokens.last().map_or((line, 1), |t| (t.line, t.end_col));
                tokens.push(Token {
                    kind: TokenKind::Newline,
                    line: at_line,
                    col: at_col,
                    end_col: at_col,
                });
            }
        }
        saved_levels.clone_from(&levels);
        let saved_depth = depth;
        let mut refusal = None;
        if depth == 0 {
            if bytes[..indent].contains(&b'\t') {
                refusal = Some(error(
                    "syntax-tab-indent",
                    "indent with spaces, not tabs",
                    line,
                    0,
                ));
            } else if indent > levels.last().unwrap().indent {
                levels.push(Level {
                    indent,
                    attributes_only: true,
                });
                tokens.push(token(TokenKind::Indent, line, 0, 0));
            } else if indent < levels.last().unwrap().indent {
                let mut popped = 0;
                let mut attributes_only = false;
                while indent < levels.last().unwrap().indent {
                    attributes_only = levels.pop().unwrap().attributes_only;
                    popped += 1;
                }
                // A single attribute-only block may shift to an intermediate indent.
                if popped == 1 && indent > levels.last().unwrap().indent && attributes_only {
                    levels.push(Level {
                        indent,
                        attributes_only: true,
                    });
                } else {
                    for _ in 0..popped {
                        tokens.push(token(TokenKind::Dedent, line, 0, 0));
                    }
                    for level in &mut levels {
                        level.attributes_only = false;
                    }
                    if indent != levels.last().unwrap().indent {
                        refusal = Some(error(
                            "syntax-bad-dedent",
                            "indentation does not match any enclosing level",
                            line,
                            0,
                        ));
                    }
                }
            }
        }
        let first = tokens.len();
        let mut pos = indent;
        while refusal.is_none() && pos < bytes.len() {
            if matches!(bytes[pos], b' ' | b'\t') {
                pos += 1;
                continue;
            }
            if text[pos..].starts_with("//") {
                break;
            }
            match scan(text, pos, line) {
                Ok((kind, end)) => {
                    if let TokenKind::Punct(punct) = &kind {
                        match punct.as_str() {
                            "(" | "[" | "{" => depth += 1,
                            ")" | "]" | "}" => depth = depth.saturating_sub(1),
                            _ => {}
                        }
                    }
                    tokens.push(token(kind, line, pos, end));
                    pos = end;
                }
                Err(err) => refusal = Some(err),
            }
        }
        if let Some(err) = refusal {
            levels.clone_from(&saved_levels);
            if tokens.len() > first {
                depth = 0;
                tokens.push(Token {
                    kind: TokenKind::Newline,
                    line,
                    col: err.col,
                    end_col: err.col,
                });
            } else {
                depth = saved_depth;
            }
            errors.push(err);
            if errors.len() == 20 {
                break;
            }
            continue;
        }
        let attribute = matches!(
            tokens.get(first).map(|t| &t.kind),
            Some(TokenKind::Ident(_))
        ) && matches!(tokens.get(first + 1).map(|t| &t.kind), Some(TokenKind::Punct(p)) if p == "=");
        if !attribute {
            for level in &mut levels {
                level.attributes_only = false;
            }
        }
        if depth == 0 {
            tokens.push(token(TokenKind::Newline, line, text.len(), text.len()));
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    for _ in 1..levels.len() {
        tokens.push(token(TokenKind::Dedent, line_count + 1, 0, 0));
    }
    tokens.push(token(TokenKind::Eof, line_count + 1, 0, 0));
    Ok(tokens)
}

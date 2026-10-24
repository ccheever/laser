//! A byte-positioned, indentation-aware lexer for Exact source text, and a
//! parser for one `fn` declaration built on it.

pub mod parser;
pub use parser::{dump, dump_to, parse_fn, FnDecl, SyntaxError};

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

/// Every punctuator, two-byte ones first; `Kind::Punct` holds an index here.
pub(crate) const PUNCTS: [&str; 26] = [
    "==", "!=", "<=", ">=", "&&", "||", "=>", "(", ")", "{", "}", "[", "]", ",", ":", "?", ".",
    "=", "+", "-", "*", "/", "%", "<", ">", "!",
];
const SINGLE_PUNCTS: &[u8; 19] = b"(){}[],:?.=+-*/%<>!";

/// A token's kind without its text: the text is `src[start..end]` of the
/// source it was lexed from, so a token owns no heap memory.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    Ident,
    /// `start..end` is the literal as written.
    Number,
    /// `start..end` is the raw text between the quotes (escapes undecoded),
    /// or a whole hex color.
    Str,
    /// `start..end` is the raw text between the backticks.
    Template,
    Punct(u8),
    Newline,
    Indent,
    Dedent,
    Eof,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Tok {
    pub kind: Kind,
    pub line: u32,
    pub col: u32,
    pub end_col: u32,
    pub start: u32,
    pub end: u32,
}

impl Tok {
    pub(crate) fn punct(&self) -> Option<&'static str> {
        match self.kind {
            Kind::Punct(i) => Some(PUNCTS[i as usize]),
            _ => None,
        }
    }
}

/// Decodes the escapes of a string or template text the lexer or parser has
/// already validated.
pub(crate) fn unescape(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = String::with_capacity(raw.len());
    let mut segment = 0;
    let mut pos = 0;
    while pos < bytes.len() {
        if bytes[pos] == b'\\' {
            out.push_str(&raw[segment..pos]);
            let escaped = raw[pos + 1..].chars().next().unwrap_or('\\');
            out.push(match escaped {
                'n' => '\n',
                't' => '\t',
                c => c,
            });
            pos += 1 + escaped.len_utf8();
            segment = pos;
        } else {
            pos += 1;
        }
    }
    out.push_str(&raw[segment.min(raw.len())..]);
    out
}

pub(crate) fn parse_number(raw: &str) -> f64 {
    raw.parse::<f64>()
        .expect("scanner produces a valid float literal")
}

#[derive(Debug, Clone, PartialEq)]
pub struct LexError {
    pub id: String,
    pub message: String,
    pub line: u32,
    pub col: u32,
}

fn tok(kind: Kind, line: u32, start: usize, end: usize) -> Tok {
    Tok {
        kind,
        line,
        col: start as u32 + 1,
        end_col: end as u32 + 1,
        start: 0,
        end: 0,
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

/// Validates the string starting at `start`; returns the range of its raw
/// contents and the index just past its closing quote.
fn string(text: &str, start: usize, line: u32) -> Result<Scanned, LexError> {
    let bytes = text.as_bytes();
    let mut pos = start + 1;
    while pos < bytes.len() {
        match bytes[pos] {
            b'"' => return Ok((Kind::Str, start + 1, pos, pos + 1)),
            b'\\' => {
                pos += 1;
                let Some(&escaped) = bytes.get(pos) else {
                    return Err(error(
                        "syntax-bad-escape",
                        format!("a `\\` ends the line, escaping nothing; {ESCAPES}"),
                        line,
                        start,
                    ));
                };
                if !matches!(escaped, b'n' | b't' | b'"' | b'\\' | b'`' | b'$') {
                    return Err(error(
                        "syntax-bad-escape",
                        format!(
                            "unknown escape `\\{}`; {ESCAPES}",
                            text[pos..].chars().next().unwrap()
                        ),
                        line,
                        start,
                    ));
                }
                pos += 1;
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

/// A scanned token: its kind, the range of its payload, and its end.
type Scanned = (Kind, usize, usize, usize);

fn scan(text: &str, start: usize, line: u32) -> Result<Scanned, LexError> {
    let bytes = text.as_bytes();
    let b = bytes[start];
    if b.is_ascii_alphabetic() || b == b'_' {
        let end = ident_end(bytes, start);
        return Ok((Kind::Ident, start, end, end));
    }
    if b == b'-' {
        if let Some(end) = vendor_end(text, start) {
            return Ok((Kind::Ident, start, end, end));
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
        // Only an exponent can overflow to infinity and be refused; the value
        // itself is parsed from the text when it is needed.
        if exponent {
            let raw = &text[start..end];
            if !parse_number(raw).is_finite() {
                return Err(error(
                    "syntax-bad-number",
                    format!("`{raw}` is not a number"),
                    line,
                    start,
                ));
            }
        }
        return Ok((Kind::Number, start, end, end));
    }
    match b {
        b'"' => return string(text, start, line),
        b'`' => {
            return template_end(bytes, start)
                .map(|end| (Kind::Template, start + 1, end - 1, end))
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
                return Ok((Kind::Str, start, end, end));
            }
            return Err(error("syntax-unexpected-char", "unexpected `#`: a hex color is `#` and 3, 4, 6 or 8 hex digits (`#1f9d62`), and a comment starts with `//`", line, start));
        }
        _ => {}
    }
    let rest = &bytes[start..];
    let (index, width) = if let Some(i) = PUNCTS[..7]
        .iter()
        .position(|p| rest.starts_with(p.as_bytes()))
    {
        (i, 2)
    } else if let Some(i) = SINGLE_PUNCTS.iter().position(|&p| p == b) {
        (7 + i, 1)
    } else {
        return Err(error(
            "syntax-unexpected-char",
            format!("unexpected `{}`", text[start..].chars().next().unwrap()),
            line,
            start,
        ));
    };
    Ok((Kind::Punct(index as u8), start, start + width, start + width))
}

#[derive(Clone, Copy)]
struct Level {
    indent: usize,
    attributes_only: bool,
}

/// Tokenize all source, returning only refusals if any line fails.
pub fn tokenize_all(src: &str) -> Result<Vec<Token>, Vec<LexError>> {
    let toks = lex(src, 0)?;
    Ok(toks
        .iter()
        .map(|t| {
            let text = &src[t.start as usize..t.end as usize];
            let kind = match t.kind {
                Kind::Ident => TokenKind::Ident(text.into()),
                Kind::Number => TokenKind::Number(parse_number(text)),
                Kind::Str => TokenKind::Str(unescape(text)),
                Kind::Template => TokenKind::Template(text.into()),
                Kind::Punct(i) => TokenKind::Punct(PUNCTS[i as usize].into()),
                Kind::Newline => TokenKind::Newline,
                Kind::Indent => TokenKind::Indent,
                Kind::Dedent => TokenKind::Dedent,
                Kind::Eof => TokenKind::Eof,
            };
            Token {
                kind,
                line: t.line,
                col: t.col,
                end_col: t.end_col,
            }
        })
        .collect())
}

/// Tokenizes `src` into compact tokens whose `start..end` ranges are offsets
/// into `src` plus `base`, returning only refusals if any line fails.
pub(crate) fn lex(src: &str, base: usize) -> Result<Vec<Tok>, Vec<LexError>> {
    // Typical source has a token per three bytes or so; reserving past what is
    // used costs no memory until it is touched, while growing may copy it all.
    let mut tokens: Vec<Tok> = Vec::with_capacity(src.len() / 2 + 16);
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
        let line_start = base + (raw.as_ptr() as usize - src.as_ptr() as usize);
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
                tokens.push(Tok {
                    kind: Kind::Newline,
                    line: at_line,
                    col: at_col,
                    end_col: at_col,
                    start: 0,
                    end: 0,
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
                tokens.push(tok(Kind::Indent, line, 0, 0));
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
                        tokens.push(tok(Kind::Dedent, line, 0, 0));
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
            if bytes[pos] == b'/' && bytes.get(pos + 1) == Some(&b'/') {
                break;
            }
            match scan(text, pos, line) {
                Ok((kind, start, stop, end)) => {
                    if let Kind::Punct(i) = kind {
                        match PUNCTS[i as usize] {
                            "(" | "[" | "{" => depth += 1,
                            ")" | "]" | "}" => depth = depth.saturating_sub(1),
                            _ => {}
                        }
                    }
                    tokens.push(Tok {
                        kind,
                        line,
                        col: pos as u32 + 1,
                        end_col: end as u32 + 1,
                        start: (line_start + start) as u32,
                        end: (line_start + stop) as u32,
                    });
                    pos = end;
                }
                Err(err) => refusal = Some(err),
            }
        }
        if let Some(err) = refusal {
            levels.clone_from(&saved_levels);
            if tokens.len() > first {
                depth = 0;
                tokens.push(Tok {
                    kind: Kind::Newline,
                    line,
                    col: err.col,
                    end_col: err.col,
                    start: 0,
                    end: 0,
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
        let attribute = matches!(tokens.get(first).map(|t| t.kind), Some(Kind::Ident))
            && tokens.get(first + 1).and_then(Tok::punct) == Some("=");
        if !attribute {
            for level in &mut levels {
                level.attributes_only = false;
            }
        }
        if depth == 0 {
            tokens.push(tok(Kind::Newline, line, text.len(), text.len()));
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    for _ in 1..levels.len() {
        tokens.push(tok(Kind::Dedent, line_count + 1, 0, 0));
    }
    tokens.push(tok(Kind::Eof, line_count + 1, 0, 0));
    Ok(tokens)
}

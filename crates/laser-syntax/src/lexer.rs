//! UTF-8 lexer with byte spans and recoverable literal diagnostics.

use crate::ast::KEYWORDS;
use crate::token::{Punct, TemplateRaw, Token, TokenKind};
use laser_core::diag::Diagnostics;
use laser_core::{Diagnostic, FileId, Rewrite, RewriteEdit, Span};

pub fn lex(file: FileId, text: &str, diags: &mut Diagnostics) -> Vec<Token> {
    lex_range(file, text, 0, text.len(), diags)
}

pub(crate) fn lex_range(
    file: FileId,
    text: &str,
    start: usize,
    end: usize,
    diags: &mut Diagnostics,
) -> Vec<Token> {
    Lexer {
        file,
        text,
        pos: start,
        end,
        diags,
    }
    .tokens()
}

struct Lexer<'a> {
    file: FileId,
    text: &'a str,
    pos: usize,
    end: usize,
    diags: &'a mut Diagnostics,
}

impl Lexer<'_> {
    fn span(&self, start: usize) -> Span {
        Span::new(self.file, start as u32, self.pos as u32)
    }
    fn peek(&self) -> Option<char> {
        self.text[self.pos..self.end].chars().next()
    }
    fn starts(&self, s: &str) -> bool {
        self.text[self.pos..self.end].starts_with(s)
    }
    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += c.len_utf8();
        Some(c)
    }
    fn error(&mut self, code: &'static str, start: usize, message: &str) {
        self.diags.push(
            Diagnostic::error(code, self.span(start), message)
                .needs_intent("needs the author's intent"),
        );
    }
    fn tokens(mut self) -> Vec<Token> {
        let mut out: Vec<Token> = Vec::new();
        while let Some(c) = self.peek() {
            let start = self.pos;
            let kind = match c {
                ' ' | '\t' | '\r' => {
                    self.bump();
                    continue;
                }
                '\n' => {
                    self.bump();
                    if let Some(Token {
                        kind: TokenKind::Newline,
                        span,
                    }) = out.last_mut()
                    {
                        span.end = self.pos as u32;
                        continue;
                    }
                    TokenKind::Newline
                }
                '/' if self.starts("//") => {
                    self.pos += 2;
                    let doc = self.peek() == Some('/');
                    if doc {
                        self.bump();
                    }
                    let content = self.pos;
                    while self.peek().is_some_and(|x| x != '\n' && x != '\r') {
                        self.bump();
                    }
                    if !doc {
                        continue;
                    }
                    let s = &self.text[content..self.pos];
                    TokenKind::DocComment(s.strip_prefix(' ').unwrap_or(s).trim_end().into())
                }
                'b' if self.starts("b\"") => {
                    self.pos += 2;
                    TokenKind::Bytes(self.quoted(start, true))
                }
                'a'..='z' | 'A'..='Z' | '_' => {
                    self.bump();
                    while self
                        .peek()
                        .is_some_and(|x| x.is_ascii_alphanumeric() || x == '_')
                    {
                        self.bump();
                    }
                    let word = &self.text[start..self.pos];
                    match KEYWORDS.iter().find(|k| **k == word) {
                        Some(k) => TokenKind::Keyword(k),
                        None => TokenKind::Ident(word.into()),
                    }
                }
                '0'..='9' => self.number(),
                '"' => {
                    self.bump();
                    TokenKind::Str(
                        String::from_utf8(self.quoted(start, false))
                            .expect("Unicode escapes produce UTF-8"),
                    )
                }
                '`' => {
                    self.bump();
                    TokenKind::Template(self.template(start))
                }
                _ => {
                    if let Some(p) = self.punct() {
                        TokenKind::Punct(p)
                    } else {
                        self.bump();
                        self.error(
                            "E_UNEXPECTED_CHARACTER",
                            start,
                            "unexpected character; expected a Laser token",
                        );
                        continue;
                    }
                }
            };
            out.push(Token {
                kind,
                span: self.span(start),
            });
        }
        out.push(Token {
            kind: TokenKind::Eof,
            span: self.span(self.pos),
        });
        out
    }
    fn number(&mut self) -> TokenKind {
        let start = self.pos;
        let radix = if self.starts("0x") {
            16
        } else if self.starts("0b") {
            2
        } else {
            10
        };
        if radix != 10 {
            self.pos += 2;
            let digits_start = self.pos;
            while self
                .peek()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
            {
                self.bump();
            }
            let digits = self.text[digits_start..self.pos].replace('_', "");
            return match u128::from_str_radix(&digits, radix) {
                Ok(v) => TokenKind::Int(v),
                Err(_) => {
                    self.error(
                        "E_BAD_LITERAL",
                        start,
                        "invalid or overflowing integer literal",
                    );
                    TokenKind::Int(0)
                }
            };
        }
        while self.peek().is_some_and(|c| c.is_ascii_digit() || c == '_') {
            self.bump();
        }
        let mut float = false;
        if self.starts(".")
            && self.text[self.pos + 1..self.end].starts_with(|c: char| c.is_ascii_digit())
        {
            float = true;
            self.bump();
            while self.peek().is_some_and(|c| c.is_ascii_digit() || c == '_') {
                self.bump();
            }
        }
        if matches!(self.peek(), Some('e' | 'E')) {
            float = true;
            self.bump();
            if matches!(self.peek(), Some('+' | '-')) {
                self.bump();
            }
            while self.peek().is_some_and(|c| c.is_ascii_digit() || c == '_') {
                self.bump();
            }
        }
        while self
            .peek()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            self.bump();
        }
        let raw = &self.text[start..self.pos];
        let digits = raw.replace('_', "");
        if float {
            if digits.parse::<f64>().is_err() {
                self.error("E_BAD_LITERAL", start, "invalid float literal");
            }
            TokenKind::Float(raw.into())
        } else {
            match digits.parse::<u128>() {
                Ok(v) => TokenKind::Int(v),
                Err(_) => {
                    self.error(
                        "E_BAD_LITERAL",
                        start,
                        "invalid or overflowing integer literal",
                    );
                    TokenKind::Int(0)
                }
            }
        }
    }
    fn quoted(&mut self, start: usize, bytes: bool) -> Vec<u8> {
        let mut out = Vec::new();
        loop {
            match self.peek() {
                Some('"') => {
                    self.bump();
                    break;
                }
                None | Some('\n' | '\r') => {
                    self.error(
                        "E_UNTERMINATED_STRING",
                        start,
                        "expected closing quote before end of line",
                    );
                    break;
                }
                Some('\\') => {
                    let escape = self.pos;
                    self.bump();
                    out.extend(self.escape(escape, bytes, false));
                }
                Some(c) => {
                    self.bump();
                    out.extend(c.to_string().bytes());
                }
            }
        }
        out
    }
    fn escape(&mut self, start: usize, bytes: bool, template: bool) -> Vec<u8> {
        let c = match self.peek() {
            None | Some('\n' | '\r') => {
                self.error("E_BAD_ESCAPE", start, "incomplete escape");
                return vec![];
            }
            Some(c) => {
                self.bump();
                c
            }
        };
        let simple = match c {
            'n' => Some(b'\n'),
            't' => Some(b'\t'),
            'r' => Some(b'\r'),
            '0' => Some(0),
            '\\' => Some(b'\\'),
            '"' => Some(b'"'),
            '`' if template => Some(b'`'),
            '$' if template => Some(b'$'),
            _ => None,
        };
        if let Some(b) = simple {
            return vec![b];
        }
        if c == 'x' && bytes {
            let mut n = 0;
            for _ in 0..2 {
                if let Some(d) = self.peek().and_then(|c| c.to_digit(16)) {
                    self.bump();
                    n = n * 16 + d;
                } else {
                    self.error("E_BAD_ESCAPE", start, "byte escape requires two hex digits");
                    return vec![];
                }
            }
            return vec![n as u8];
        }
        if c == 'u' && !bytes && self.peek() == Some('{') {
            self.bump();
            let digits = self.pos;
            while self.peek().is_some_and(|c| c.is_ascii_hexdigit()) {
                self.bump();
            }
            let raw = &self.text[digits..self.pos];
            let n = u32::from_str_radix(raw, 16).ok();
            let closed = self.peek() == Some('}');
            if closed {
                self.bump();
            }
            if closed && !raw.is_empty() && raw.len() <= 6 {
                if let Some(n) = n {
                    if (0xD800..=0xDFFF).contains(&n) {
                        self.error(
                            "E_LONE_SURROGATE",
                            start,
                            "a surrogate is not a Unicode scalar value",
                        );
                        return vec![];
                    }
                    if let Some(c) = char::from_u32(n) {
                        return c.to_string().into_bytes();
                    }
                }
            }
            self.error(
                "E_BAD_ESCAPE",
                start,
                "expected a Unicode scalar escape \\u{HEX}",
            );
            return vec![];
        }
        self.error("E_BAD_ESCAPE", start, "unsupported escape in this literal");
        vec![]
    }
    fn template(&mut self, start: usize) -> Vec<TemplateRaw> {
        let mut parts = Vec::new();
        let mut text = String::new();
        loop {
            match self.peek() {
                None => {
                    self.error("E_UNTERMINATED_STRING", start, "expected closing backtick");
                    break;
                }
                Some('`') => {
                    self.bump();
                    break;
                }
                Some('\\') => {
                    let at = self.pos;
                    self.bump();
                    text.push_str(
                        &String::from_utf8(self.escape(at, false, true)).expect("UTF-8 escape"),
                    );
                }
                Some('$') if self.starts("${") => {
                    parts.push(TemplateRaw::Str(std::mem::take(&mut text)));
                    self.pos += 2;
                    let hole_start = self.pos;
                    self.hole();
                    parts.push(TemplateRaw::Hole(self.span(hole_start)));
                    if self.peek() == Some('}') {
                        self.bump();
                    } else {
                        self.error(
                            "E_UNTERMINATED_STRING",
                            start,
                            "expected closing brace in template hole",
                        );
                        break;
                    }
                }
                Some(c) => {
                    self.bump();
                    text.push(c);
                }
            }
        }
        parts.push(TemplateRaw::Str(text));
        parts
    }
    fn hole(&mut self) {
        let mut depth = 0;
        while let Some(c) = self.peek() {
            match c {
                '}' if depth == 0 => return,
                '{' => {
                    depth += 1;
                    self.bump();
                }
                '}' => {
                    depth -= 1;
                    self.bump();
                }
                '"' => {
                    // Hole contents are diagnosed by their recursive lexer, exactly once.
                    self.bump();
                    while let Some(c) = self.bump() {
                        if c == '"' {
                            break;
                        }
                        if c == '\\' {
                            self.bump();
                        }
                    }
                }
                '`' => {
                    self.bump();
                    self.skip_template();
                }
                '/' if self.starts("//") => {
                    while self.peek().is_some_and(|c| c != '\n') {
                        self.bump();
                    }
                }
                _ => {
                    self.bump();
                }
            }
        }
    }
    fn skip_template(&mut self) {
        while let Some(c) = self.bump() {
            match c {
                '`' => return,
                '\\' => {
                    self.bump();
                }
                '$' if self.peek() == Some('{') => {
                    self.bump();
                    self.hole();
                    if self.peek() == Some('}') {
                        self.bump();
                    }
                }
                _ => {}
            }
        }
    }
    fn punct(&mut self) -> Option<Punct> {
        use Punct::*;
        const PUNCTS: &[Punct] = &[
            DotDotEq, DotDot, ColonColon, Arrow, FatArrow, PipePipe, AmpAmp, EqEq, Ne, Le, Ge, Shl,
            Shr, PlusEq, MinusEq, StarEq, SlashEq, PercentEq, LParen, RParen, LBrace, RBrace,
            LBracket, RBracket, Comma, Semicolon, Dot, Colon, Bang, Question, At, Hash, Pipe, Amp,
            Caret, Plus, Minus, Star, Slash, Percent, Eq, Lt, Gt, Apostrophe,
        ];
        let p = *PUNCTS.iter().find(|p| self.starts(p.as_str()))?;
        let start = self.pos;
        self.pos += p.as_str().len();
        if p == Semicolon {
            self.diags.push(
                Diagnostic::error(
                    "E_UNEXPECTED_CHARACTER",
                    self.span(start),
                    "newline terminates statements; Laser has no `;`",
                )
                .with_divergence("D001")
                .needs_intent(
                    "replace statement separators with newlines; omit a trailing semicolon",
                ),
            );
        }
        if p == ColonColon {
            let span = self.span(start);
            self.diags.push(
                Diagnostic::error(
                    "E_UNEXPECTED_TOKEN",
                    span,
                    "paths use `.`; `::` is reserved",
                )
                .with_divergence("D002")
                .with_rewrite(Rewrite {
                    edits: vec![RewriteEdit {
                        span,
                        text: ".".into(),
                    }],
                    explains: "replace `::` with `.`".into(),
                }),
            );
        }
        Some(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tokens(src: &str) -> (Vec<TokenKind>, Diagnostics) {
        let mut d = Diagnostics::new();
        let t = lex(FileId(7), src, &mut d)
            .into_iter()
            .map(|t| t.kind)
            .collect();
        (t, d)
    }
    #[test]
    fn literals_and_docs() {
        let (t, d) = tokens(
            "/// doc\n// ignored\n\n42 0xFF 0b1010 1_000 1.5 2e10 1_000.5 \"a\\n\\t\\r\\\\\\\"\\0\\u{1F525}\" b\"\\xFF\\0\" true false () self Self",
        );
        assert!(!d.has_errors(), "{d:?}");
        assert_eq!(t[0], TokenKind::DocComment("doc".into()));
        assert_eq!(t[1], TokenKind::Newline);
        assert_eq!(
            &t[2..6],
            &[
                TokenKind::Int(42),
                TokenKind::Int(255),
                TokenKind::Int(10),
                TokenKind::Int(1000)
            ]
        );
        assert_eq!(t[8], TokenKind::Float("1_000.5".into()));
        assert_eq!(t[9], TokenKind::Str("a\n\t\r\\\"\0🔥".into()));
        assert_eq!(t[10], TokenKind::Bytes(vec![255, 0]));
        assert_eq!(t[15], TokenKind::Keyword("self"));
        assert_eq!(t[16], TokenKind::Keyword("Self"));
    }
    #[test]
    fn errors_recover() {
        let (_, d) = tokens(
            "é \"\\q\" \"\\u{D800}\" 0b12 340282366920938463463374607431768211456\n\"open\n\"ok\" b\"\\u{41}\" b\"\\xQ\" ::",
        );
        assert_eq!(
            d.items.iter().map(|x| x.code).collect::<Vec<_>>(),
            [
                "E_UNEXPECTED_CHARACTER",
                "E_BAD_ESCAPE",
                "E_LONE_SURROGATE",
                "E_BAD_LITERAL",
                "E_BAD_LITERAL",
                "E_UNTERMINATED_STRING",
                "E_BAD_ESCAPE",
                "E_BAD_ESCAPE",
                "E_UNEXPECTED_TOKEN"
            ]
        );
        assert_eq!(
            d.items.last().unwrap().rewrite.as_ref().unwrap().edits[0].text,
            "."
        );
    }
    #[test]
    fn templates_balance_nested_code_and_keep_byte_spans() {
        let src = "`🔥 ${f(\"}\", `nested ${x}`)} end`";
        let (t, d) = tokens(src);
        assert!(!d.has_errors());
        let TokenKind::Template(parts) = &t[0] else {
            panic!()
        };
        let TemplateRaw::Hole(span) = parts[1] else {
            panic!()
        };
        assert_eq!(
            &src[span.start as usize..span.end as usize],
            "f(\"}\", `nested ${x}`)"
        );
    }
}

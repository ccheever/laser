/// Tokenizes through the joined K module.
pub struct Lexer;

fn span(w: &[u32]) -> Span {
    Span::at(w[1], w[2], w[3], w[4])
}

impl Lexer {
    fn run(src: &str, origin: Span, mode: u32) -> (Vec<Token>, Vec<RawToken>, Vec<LexError>) {
        let size = src.len();
        let mut raw = vec![0; 5 * size];
        let mut tokens = vec![0; 11 * (4 * size + 3)];
        let mut errors = [0; 140];
        let mut text = vec![0; size + 8192];
        let mut stack = vec![0; size + 1];
        let r = syntax_ffi::cs_lex(
            src.as_bytes(),
            origin.line,
            origin.col,
            origin.source_id,
            mode,
            &mut raw,
            &mut tokens,
            &mut errors,
            &mut text,
            &mut stack,
        )
        .unwrap();
        assert_eq!(r.status, 0, "K lexer refusal at {}", r.progress);
        let s = std::str::from_utf8(&text[..r.bytes as usize]).unwrap();
        let tokens = tokens[..r.count as usize * 11]
            .chunks_exact(11)
            .map(|w| {
                let value = &s[w[6] as usize..w[7] as usize];
                let number = f64::from_bits(u64::from(w[8]) | (u64::from(w[9]) << 32));
                let kind = match w[0] {
                    0 => TokenKind::Ident(value.into()),
                    1 => TokenKind::Number(number),
                    2 => TokenKind::Unit(number, crate::grammar_table::KNOWN_UNITS[w[10] as usize]),
                    3 => TokenKind::Str(value.into()),
                    4 => TokenKind::Template(value.into()),
                    5 => TokenKind::Punct(crate::grammar_table::punct(value)),
                    6 => TokenKind::Newline,
                    7 => TokenKind::Indent,
                    8 => TokenKind::Dedent,
                    9 => TokenKind::Eof,
                    other => panic!("invalid K token {other}"),
                };
                Token {
                    kind,
                    span: span(w),
                    raw_idx: (w[5] != u32::MAX).then_some(w[5]),
                }
            })
            .collect();
        let errors = errors[..r.errors as usize * 7]
            .chunks_exact(7)
            .map(|w| LexError {
                id: crate::grammar_table::LEX_IDS[w[0] as usize - 1],
                span: span(w),
                message: s[w[5] as usize..w[6] as usize].into(),
            })
            .collect();
        let rows = if mode == 2 {
            crate::lex_raw::decode(&raw[..r.raw_count as usize * 5])
        } else {
            Vec::new()
        };
        (tokens, rows, errors)
    }

    /// Start at a standalone line.
    pub fn tokenize(src: &str, first_line: u32) -> Result<Vec<Token>, LexError> {
        Self::tokenize_at(src, Span::point(first_line, 1))
    }

    /// Return the first diagnostic.
    pub fn tokenize_at(src: &str, origin: Span) -> Result<Vec<Token>, LexError> {
        let (rows, _, mut errors) = Self::run(src, origin, 1);
        match errors.pop() {
            Some(e) => Err(e),
            None => Ok(rows),
        }
    }

    /// Return the diagnostic vector.
    pub fn tokenize_all(src: &str, origin: Span) -> Result<Vec<Token>, Vec<LexError>> {
        let (rows, _, errors) = Self::run(src, origin, 0);
        if errors.is_empty() {
            Ok(rows)
        } else {
            Err(errors)
        }
    }

    pub(crate) fn tokenize_with_raw(
        src: &str,
        origin: Span,
    ) -> (Vec<Token>, Vec<RawToken>, Vec<LexError>) {
        Self::run(src, origin, 2)
    }
    pub(crate) fn tokenize_recovering(src: &str, origin: Span) -> (Vec<Token>, Vec<LexError>) {
        let (rows, _, errors) = Self::run(src, origin, 2);
        (rows, errors)
    }
}

pub(crate) fn escape(rest: &str) -> Result<(char, usize), String> {
    let mut msg = [0; 512];
    let r = syntax_ffi::cs_escape_query(rest.as_bytes(), &mut msg).unwrap();
    if r.refusal == 0 {
        Ok((char::from_u32(r.code).unwrap(), r.next as usize))
    } else {
        Err(std::str::from_utf8(&msg[..r.next as usize]).unwrap().into())
    }
}

fn close(src: &str, start: usize, expr: bool) -> Option<usize> {
    let mut stack = vec![0; src.len() + 1];
    let r =
        syntax_ffi::cs_template_query(src.as_bytes(), start.try_into().unwrap(), expr, &mut stack)
            .unwrap();
    assert_eq!(r.status, 0);
    ((r.value as usize) < src.len()).then_some(r.value as usize)
}
pub(crate) fn template_literal_end(src: &str, start: usize) -> Option<usize> {
    close(src, start, false)
}
pub(crate) fn template_expr_end(src: &str) -> Option<usize> {
    close(src, 0, true)
}

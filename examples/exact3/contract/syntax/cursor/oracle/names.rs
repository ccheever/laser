// The scratch parser borrows encoded tokens and translates K results.
use super::*;

pub(super) struct PlatformKeys;
pub(super) const PLATFORM_KEYS: PlatformKeys = PlatformKeys;

impl PlatformKeys {
    pub(super) fn contains(&self, word: &&str) -> bool {
        syntax_ffi::cs_is_platform(word.as_bytes()).unwrap()
    }
}

/// Whether this word is reserved at a binding site.
pub fn is_reserved(w: &str) -> bool {
    syntax_ffi::cs_is_reserved(w.as_bytes()).unwrap()
}

fn message(write: impl Fn(&mut [u8]) -> u32) -> String {
    let mut dst = vec![0; 512];
    loop {
        let n = write(&mut dst);
        if n != u32::MAX {
            dst.truncate(n as usize);
            return String::from_utf8(dst).unwrap();
        }
        dst.resize(2 * dst.len(), 0);
    }
}

pub(super) fn reserved_message(w: &str) -> String {
    message(|dst| syntax_ffi::cs_reserved_message(w.as_bytes(), dst).unwrap())
}

pub(super) fn section_hint(word: &str) -> String {
    message(|dst| syntax_ffi::cs_section_hint(word.as_bytes(), dst).unwrap())
}

pub(super) fn timer_hint(word: &str, line: &[Token]) -> String {
    let (rows, bytes) = Parser::encode_tokens(line);
    message(|dst| syntax_ffi::cs_timer_hint(word.as_bytes(), &rows, &bytes, dst).unwrap())
}

pub(super) fn unique_attrs(attrs: &[Attr], owner: &str) -> R<()> {
    let mut ranges: Vec<u32> = Vec::with_capacity(attrs.len() * 2);
    let mut text = vec![];
    for attr in attrs {
        ranges.push(text.len().try_into().unwrap());
        text.extend_from_slice(attr.name.as_bytes());
        ranges.push(text.len().try_into().unwrap());
    }
    let id = syntax_ffi::cs_unique_attrs(&ranges, &text).unwrap();
    if id == u32::MAX {
        return Ok(());
    }
    let attr = &attrs[id as usize];
    Err(SyntaxError {
        id: "syntax-duplicate-attr",
        message: message(|dst| {
            syntax_ffi::cs_p_duplicate_attr(attr.name.as_bytes(), owner.as_bytes(), dst).unwrap()
        }),
        span: attr.span,
    })
}

impl Parser<'_> {
    #[inline(never)]
    fn name_policy(
        &self,
        mode: u32,
        w: &str,
        name: &str,
        form: &str,
        id: &'static str,
    ) -> R<usize> {
        let (rows, text) = self
            .loan
            .get_or_init(|| self.token_window(0, self.tokens.len()));
        let mut bytes = vec![];
        loop {
            let r = syntax_ffi::cs_p_name_policy(
                mode,
                self.pos.try_into().unwrap(),
                rows,
                text,
                w.as_bytes(),
                name.as_bytes(),
                form.as_bytes(),
                &mut bytes,
            )
            .unwrap();
            let id = match r.status {
                0 => return Ok(r.value as usize),
                1 => id,
                2 => "syntax-expected-expression",
                8 => "syntax-expected",
                11 => "syntax-expected-newline",
                17 => "syntax-persist-derive",
                u32::MAX => {
                    bytes.resize(512.max(bytes.len() * 2), 0);
                    continue;
                }
                _ => panic!("invalid name status"),
            };
            bytes.truncate(r.value as usize);
            return Err(SyntaxError {
                id,
                span: self.peek().span,
                message: String::from_utf8(bytes).unwrap(),
            });
        }
    }

    pub(super) fn continued_expression<T>(&self, id: &'static str) -> Option<R<T>> {
        self.name_policy(0, "", "", "", id).err().map(Err)
    }

    pub(super) fn after_else(&mut self, _choice: &str) -> R<()> {
        self.newline()
    }

    pub(super) fn on_its_line(&self, what: &str) -> R<()> {
        self.name_policy(1, what, "", "", "").map(|_| ())
    }

    pub(super) fn type_annotation(&self, w: &str, name: &str, form: &str) -> R<()> {
        self.name_policy(2, w, name, form, "").map(|_| ())
    }

    pub(super) fn persist_word(&mut self, w: &str, name: &str) -> R<Option<Span>> {
        let start = self.pos;
        self.pos = self.name_policy(3, w, name, "", "")?;
        Ok((start != self.pos).then(|| self.tokens[start].span))
    }

    pub(super) fn ident(&mut self) -> R<(String, Span)> {
        self.read_name(3)
    }

    fn read_name(&mut self, mode: u32) -> R<(String, Span)> {
        let at = self.pos;
        let span = self.consume_expected(mode, "")?;
        let TokenKind::Ident(word) = &self.tokens[at].kind else {
            unreachable!()
        };
        Ok((word.clone(), span))
    }

    pub(super) fn field_name(&mut self) -> R<(String, Span)> {
        self.read_name(4)
    }

    pub(super) fn dotted_name_ahead(&self) -> Option<usize> {
        let n = self.name_policy(4, "", "", "", "").unwrap();
        (n != 0).then_some(n)
    }

    pub(super) fn platform_attr_ahead(&self) -> bool {
        self.name_policy(5, "", "", "", "").unwrap() != 0
    }

    #[inline(never)]
    fn read_key(&mut self, words: usize) -> (String, u32) {
        let (rows, text) = self
            .loan
            .get_or_init(|| self.token_window(0, self.tokens.len()));
        let mut state = [0; 2];
        let mut bytes = vec![0; 64];
        loop {
            let key = syntax_ffi::cs_p_read_key(
                words.try_into().unwrap(),
                self.pos.try_into().unwrap(),
                rows,
                text,
                &mut state,
                &mut bytes,
            )
            .unwrap();
            if key.status == 6 {
                bytes.resize(bytes.len() * 2, 0);
                continue;
            }
            assert_eq!(key.status, 0);
            self.pos = state[0] as usize;
            bytes.truncate(key.value as usize);
            return (String::from_utf8(bytes).unwrap(), state[1]);
        }
    }

    pub(super) fn platform_attr_name(&mut self) -> (String, Span) {
        let mut span = self.peek().span;
        let (name, end) = self.read_key(0);
        span.end_col = end;
        (name, span)
    }

    pub(super) fn dotted_arg(&mut self, words: usize) -> R<Expr> {
        let span = self.peek().span;
        let (name, _) = self.read_key(words);
        let value = self.expr()?;
        // Three temporary handles refer to the caller's name, expression and span.
        let mut cells = [0; 4];
        let row =
            syntax_ffi::cs_p_named_row(self.last.try_into().unwrap(), 1, 2, 3, &mut cells).unwrap();
        assert_eq!(
            (row.status, row.value, &cells[..3]),
            (0, 11, &[1, 2, 3][..])
        );
        self.last = cells[3].try_into().unwrap();
        Ok(Expr::NamedArg(name, Box::new(value), span))
    }
}

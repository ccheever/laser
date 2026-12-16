//! Translate the published lexer prefix and checked K document rows.
use super::*;
use crate::{CallFailure, FetchFailure, MidiStep};
const NONE: u64 = u32::MAX as u64;
pub(super) const LAUNCH: [&str; 11] = [
    "size",
    "at",
    "epoch",
    "time-zone",
    "locale",
    "seed",
    "fresh",
    "before",
    "answer",
    "fail",
    "prefer",
];

fn tag(s: &Step) -> u32 {
    Step::KINDS
        .iter()
        .position(|k| *k == s.kind())
        .unwrap()
        .try_into()
        .unwrap()
}
fn selector(s: &Step) -> (&[u8], Option<&[u8]>) {
    match s {
        Step::AnswerFetch { prefix, method, .. } => {
            (prefix.as_bytes(), method.as_deref().map(str::as_bytes))
        }
        Step::FailFetch { prefix, .. } => (prefix.as_bytes(), None),
        Step::FailCall { source, .. } => (source.as_bytes(), None),
        Step::Prefer { name, .. } => (name.as_bytes(), None),
        _ => (&[], None),
    }
}
/// Whether this step can lead a test.
pub fn is_launch(s: &Step) -> bool {
    steps_ffi::cs_is_launch(tag(s)).unwrap()
}
/// Whether two launch selectors coincide.
pub fn same_launch(a: &Step, b: &Step) -> bool {
    let (x, m) = selector(a);
    let (y, n) = selector(b);
    steps_ffi::cs_same_launch(
        tag(a),
        x,
        m.unwrap_or_default(),
        m.is_some(),
        tag(b),
        y,
        n.unwrap_or_default(),
        n.is_some(),
    )
    .unwrap()
}
pub(super) fn launch_word(s: &Step) -> &'static str {
    let mut word = [0; 16];
    let n = steps_ffi::cs_launch_word(tag(s), &mut word).unwrap();
    LAUNCH
        .into_iter()
        .chain(["", "before data", "answer fetch", "fail fetch", "fail call"])
        .find(|w| w.as_bytes() == &word[..n as usize])
        .unwrap()
}

fn diagnostic(code: u32) -> &'static str {
    match code {
        501 => "syntax-expected-step",
        502 => "syntax-expected-name",
        503 => "syntax-expected-newline",
        504 => "syntax-expected",
        505 => "syntax-expected-string",
        506 => "syntax-json-depth",
        507 => "syntax-font-weight",
        508 => "syntax-font-faces",
        509 => "syntax-duplicate-declaration",
        510 => "syntax-empty-block",
        _ => panic!("invalid K diagnostic {code}"),
    }
}
fn word_count(tokens: usize) -> Option<usize> {
    let n = tokens.checked_mul(11)?;
    u32::try_from(n).ok().map(|_| n)
}

fn grow(size: usize) -> Option<usize> {
    let next = size.saturating_mul(2).min(u32::MAX as usize);
    (next > size).then_some(next)
}

fn byte_capacity(size: usize) -> usize {
    size.saturating_mul(2).min(u32::MAX as usize)
}

fn pack(tokens: &[Token]) -> Option<(Vec<u32>, Vec<u8>)> {
    let mut words = Vec::with_capacity(word_count(tokens.len())?);
    let mut text = Vec::new();
    for t in tokens {
        let s = t.span;
        let start = u32::try_from(text.len()).ok()?;
        let mut bits = 0;
        let mut unit = u32::MAX;
        use TokenKind::*;
        let kind = match &t.kind {
            Ident(v) => {
                text.extend(v.as_bytes());
                0
            }
            Number(n) => {
                bits = n.to_bits();
                1
            }
            Unit(n, u) => {
                bits = n.to_bits();
                unit = crate::grammar_table::KNOWN_UNITS
                    .iter()
                    .position(|v| v == u)
                    .unwrap()
                    .try_into()
                    .unwrap();
                2
            }
            Str(v) => {
                text.extend(v.as_bytes());
                3
            }
            Template(v) => {
                text.extend(v.as_bytes());
                4
            }
            Punct(v) => {
                text.extend(v.as_bytes());
                5
            }
            Newline => 6,
            Indent => 7,
            Dedent => 8,
            Eof => 9,
        };
        words.extend([
            kind,
            s.line,
            s.col,
            s.end_col,
            s.source_id,
            t.raw_idx.unwrap_or(u32::MAX),
            start,
            text.len().try_into().ok()?,
            bits as u32,
            (bits >> 32) as u32,
            unit,
        ]);
    }
    Some((words, text))
}

struct Document {
    rows: Vec<u32>,
    cells: Vec<u64>,
    ranges: Vec<u32>,
    edges: Vec<u32>,
    buf: Vec<u8>,
}
impl Document {
    fn fields(&self, id: u64) -> &[u64] {
        let r = &self.rows[id as usize * 4..];
        &self.cells[r[2] as usize..r[3] as usize]
    }
    fn span(&self, id: u64) -> Span {
        let a = self.fields(id);
        let mut s = Span::at(
            a[0].try_into().unwrap(),
            a[1].try_into().unwrap(),
            a[2].try_into().unwrap(),
            a[3].try_into().unwrap(),
        );
        s.expression = std::num::NonZeroU32::new(a[4].try_into().unwrap());
        s
    }
    fn range(&self, id: u64) -> std::ops::Range<usize> {
        let a = &self.ranges[id as usize * 2..];
        a[0] as usize..a[1] as usize
    }
    fn list(&self, id: u64) -> impl Iterator<Item = u64> + '_ {
        self.edges[self.range(id)].iter().copied().map(u64::from)
    }
    fn string(&self, id: u64) -> String {
        String::from_utf8(self.buf[self.range(id)].to_vec()).unwrap()
    }
    fn point(&self, id: u64) -> (f64, f64) {
        let a = self.fields(id);
        (f64::from_bits(a[0]), f64::from_bits(a[1]))
    }
    fn destination(&self, id: u64) -> (String, Option<(f64, f64)>) {
        let a = self.fields(id);
        (self.string(a[0]), (a[1] != NONE).then(|| self.point(a[1])))
    }
    fn font(&self, id: u64) -> FontDecl {
        let a = self.fields(id);
        FontDecl {
            name: self.string(a[0]),
            faces: self
                .list(a[1])
                .map(|x| {
                    let f = self.fields(x);
                    FontFaceDecl {
                        weight: (f[0] != NONE).then(|| {
                            let w = self.fields(f[0]);
                            [w[0].try_into().unwrap(), w[1].try_into().unwrap()]
                        }),
                        italic: f[1] != 0,
                        source: self.string(f[2]),
                        span: self.span(f[3]),
                    }
                })
                .collect(),
            span: self.span(a[2]),
        }
    }
    fn sound(&self, id: u64) -> SoundDecl {
        let a = self.fields(id);
        SoundDecl {
            source: self.string(a[0]),
            span: self.span(a[1]),
        }
    }
    fn test(&self, id: u64) -> TestDecl {
        let a = self.fields(id);
        TestDecl {
            name: self.string(a[0]),
            hosts: self.list(a[1]).map(|x| self.string(x)).collect(),
            steps: self.list(a[2]).map(|x| self.step(x)).collect(),
            span: self.span(a[3]),
        }
    }
}
impl Parser<'_> {
    fn k_steps<T>(&mut self, op: u32, context: &str, decode: fn(&Document, u64) -> T) -> R<T> {
        let limit = || SyntaxError {
            id: "syntax-limit",
            span: self.peek().span,
            message: "step input exceeds the K slice limit".into(),
        };
        let pos = u32::try_from(self.pos).map_err(|_| limit())?;
        if u32::try_from(self.source.len()).is_err() || u32::try_from(context.len()).is_err() {
            return Err(limit());
        }
        let (tokens, text) = self
            .step_tokens
            .get_or_init(|| pack(&self.tokens))
            .as_ref()
            .ok_or_else(limit)?;
        let mut state = [0; 8];
        let mut size = 64usize;
        loop {
            let mut d = Document {
                rows: vec![0; size],
                cells: vec![0; size],
                ranges: vec![0; size],
                edges: vec![0; size],
                buf: vec![0; byte_capacity(size)],
            };
            let mut msg = vec![0; byte_capacity(size)];
            let mut side = vec![0; size];
            let mut kinds = vec![0; size];
            let occurrences = self
                .expression_ranges
                .len()
                .try_into()
                .expect("source expression limit");
            let r = steps_ffi::cs_steps_parse_utf8(
                op,
                pos,
                occurrences,
                tokens,
                text,
                self.source.as_bytes(),
                context.as_bytes(),
                &mut state,
                &mut d.rows,
                &mut d.cells,
                &mut d.ranges,
                &mut kinds,
                &mut d.edges,
                &mut d.buf,
                &mut side,
                &mut msg,
                &mut vec![0; size],
                &mut vec![0; size],
            )
            .unwrap();
            if r.status == 7 {
                panic!("source expression limit");
            }
            if r.status == 3 {
                size = grow(size).ok_or_else(limit)?;
                continue;
            }
            // TRACE
            self.pos = state[0] as usize;
            for a in side[..state[1] as usize * 4].chunks_exact(4) {
                let span = |i: u32| self.tokens[i as usize].span;
                match a[0] {
                    0 => {
                        assert_eq!(a[1] as usize, self.expression_ranges.len() + 1);
                        self.expression_ranges.push((span(a[2]), span(a[3])));
                    }
                    2 => {
                        self.names.names.insert(span(a[1]), span(a[2]));
                    }
                    _ => panic!("invalid K side record"),
                }
            }
            if r.status != 0 {
                return Err(SyntaxError {
                    id: diagnostic(r.status),
                    span: self.tokens[r.value as usize].span,
                    message: String::from_utf8(msg[..state[2] as usize].to_vec()).unwrap(),
                });
            }
            return Ok(decode(&d, r.value.into()));
        }
    }
    pub(super) fn step_number(&mut self, what: &str) -> R<f64> {
        self.k_steps(5, what, |d, id| f64::from_bits(d.fields(id)[0]))
    }
    pub(super) fn step(&mut self) -> R<Step> {
        self.k_steps(0, "", Document::step)
    }
    pub(super) fn test_decl(&mut self) -> R<TestDecl> {
        self.k_steps(1, "", Document::test)
    }
    pub(super) fn font_decl(&mut self) -> R<FontDecl> {
        self.k_steps(2, "", Document::font)
    }
    pub(super) fn sound_decl(&mut self) -> R<SoundDecl> {
        self.k_steps(3, "", Document::sound)
    }
    pub(super) fn str_lit(&mut self, what: &str) -> R<String> {
        self.k_steps(4, what, Document::string)
    }
}

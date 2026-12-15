//! Parser loans for the K view group. Handles index the current token stream
//! or a child result retained for this call. No grammar fallback.
use super::*;
use crate::{anatomy::PartDecl, cst::SyntaxKind};
const NONE: u32 = u32::MAX;
struct Loan {
    tokens: std::rc::Rc<Vec<u32>>,
    text: std::rc::Rc<Vec<u8>>,
    f: [u32; 32],
    rows: Vec<u32>,
    keys: Vec<u32>,
    names: Vec<u8>,
    context: String,
    dst: Vec<u8>,
    events: Vec<u32>,
}
fn kind(k: &TokenKind) -> u32 {
    use TokenKind::*;
    match k {
        Ident(_) => 0,
        Number(_) => 1,
        Unit(..) => 2,
        Str(_) => 3,
        Template(_) => 4,
        Punct(_) => 5,
        Newline => 6,
        Indent => 7,
        Dedent => 8,
        Eof => 9,
    }
}
fn tag(e: &Expr) -> u32 {
    match e {
        Expr::Number(..) => 0,
        Expr::Str(..) => 1,
        Expr::Bool(..) => 3,
        Expr::Ident(..) => 7,
        Expr::Call(..) => 10,
        _ => NONE,
    }
}
fn diagnostic(code: u32) -> &'static str {
    match code {
        401 => "syntax-expected-name",
        402 => "syntax-expected",
        403 => "syntax-expected-newline",
        404 => "syntax-empty-block",
        405 => "syntax-duplicate-declaration",
        406 => "syntax-part-groups",
        407 => "syntax-theme-entry",
        408 => "syntax-color-profile-name",
        409 => "syntax-expected-attr",
        410 => "syntax-duplicate-attr",
        411 => "syntax-keyframe-selector",
        412 => "contract-keyframe-literal",
        413 => "syntax-part",
        414 => "syntax-state",
        415 => "syntax-legacy-brace-block",
        416 => "syntax-expected-string",
        417 => "syntax-heading-level",
        418 => "syntax-case-arrow",
        419 => "syntax-expected-path",
        420 => "syntax-legacy-else-if",
        421 => "syntax-view-depth",
        422 => "contract-match-arms",
        423 => "syntax-enum-match",
        424 => "syntax-chrome-field",
        425 => "syntax-chrome-value",
        426 => "syntax-expected-expression",
        427 => "syntax-media-unsupported",
        428 => "contract-style-literal",
        429 => "syntax-source-line",
        _ => panic!("unexpected view status {code}"),
    }
}
fn event(k: u32) -> SyntaxKind {
    use SyntaxKind::*;
    match k {
        3 => IndentBlock,
        8 => SlashdashItem,
        10 => StyleDecl,
        11 => ApiDecl,
        12 => AssertDecl,
        13 => AssertScenario,
        14 => PreviewDecl,
        15 => AppDecl,
        16 => DataDecl,
        17 => FragmentDecl,
        18 => QueryDecl,
        19 => ChromeBlock,
        24 => StateBlock,
        25 => PartBlock,
        26 => MediaBlock,
        _ => panic!("unexpected event {k}"),
    }
}
fn view_index(n: usize) -> u32 {
    u32::try_from(n).expect("view document index exceeds u32")
}
fn refused(status: u32, span: Span) -> SyntaxError {
    SyntaxError {
        id: "syntax-view-capacity",
        span,
        message: format!("K view loan refused ({status})"),
    }
}
fn capacity(
    tokens: usize,
    text: usize,
    keys: usize,
    names: usize,
    context: usize,
    span: Span,
) -> R<usize> {
    #[cfg(cs_view_audit)]
    if skip_view(34) {
        return Ok(0);
    }
    let r = view_ffi::cs_view_capacity(
        tokens as u64,
        text as u64,
        keys as u64,
        names as u64,
        context as u64,
    )
    .unwrap();
    #[cfg(cs_view_audit)]
    hit_view(34);
    if r.status != 0 {
        return Err(refused(r.status, span));
    }
    Ok(r.value as usize)
}
impl Loan {
    fn new(p: &Parser<'_>) -> R<Box<Self>> {
        if p.view_tokens.get().is_none() {
            let bytes = p
                .tokens
                .iter()
                .map(|t| match &t.kind {
                    TokenKind::Ident(s) | TokenKind::Str(s) | TokenKind::Template(s) => s.len(),
                    TokenKind::Punct(s) => s.len(),
                    _ => 0,
                })
                .sum();
            capacity(p.tokens.len(), bytes, 0, 0, 0, p.tokens[0].span)?;
        }
        let (tokens, text, _) = p.view_tokens.get_or_init(|| {
            let mut tokens = Vec::with_capacity(11 * p.tokens.len());
            let mut text = Vec::new();
            for t in &p.tokens {
                let at = t.span;
                let start = view_index(text.len());
                let mut bits = 0;
                let mut unit = NONE;
                match &t.kind {
                    TokenKind::Ident(s) | TokenKind::Str(s) | TokenKind::Template(s) => {
                        text.extend(s.as_bytes())
                    }
                    TokenKind::Punct(s) => text.extend(s.as_bytes()),
                    TokenKind::Number(n) => bits = n.to_bits(),
                    TokenKind::Unit(n, u) => {
                        bits = n.to_bits();
                        unit = view_index(
                            crate::grammar_table::KNOWN_UNITS
                                .iter()
                                .position(|v| v == u)
                                .unwrap(),
                        );
                    }
                    _ => {}
                }
                tokens.extend([
                    kind(&t.kind),
                    at.line,
                    at.col,
                    at.end_col,
                    at.source_id,
                    t.raw_idx.unwrap_or(NONE),
                    start,
                    view_index(text.len()),
                    bits as u32,
                    (bits >> 32) as u32,
                    unit,
                ]);
            }
            (
                std::rc::Rc::new(tokens),
                std::rc::Rc::new(text),
                std::cell::Cell::new(false),
            )
        });
        let mut f = [0; 32];
        f[10] = NONE;
        Ok(Box::new(Self {
            tokens: tokens.clone(),
            text: text.clone(),
            f,
            // Scratch starts empty and grows only when K asks, so every
            // differential input that needs scratch also replays a step.
            rows: vec![],
            keys: vec![],
            names: vec![],
            context: String::new(),
            dst: vec![],
            events: vec![],
        }))
    }
    fn key(&mut self, s: &str) {
        self.names.extend(s.as_bytes());
        self.keys
            .push(u32::try_from(self.names.len()).unwrap_or(NONE));
    }
    fn attrs(&mut self, attrs: &[Attr]) {
        self.keys.clear();
        self.names.clear();
        for a in attrs {
            self.key(&a.name)
        }
    }
    fn previous(&mut self, s: Span) {
        self.f[7] = 1;
        self.f[8] = s.line;
        self.f[9] = s.col;
    }
    fn step(&mut self, p: &mut Parser<'_>, op: u32) -> R<(u32, u32)> {
        #[cfg(cs_view_audit)]
        if skip_view(op) {
            return Err(refused(0, p.tokens[p.pos].span));
        }
        let size = capacity(
            p.tokens.len(),
            self.text.len(),
            self.keys.len(),
            self.names.len(),
            self.context.len(),
            p.tokens[p.pos].span,
        )?;
        self.f[6] = if p.cst.is_some() { 0 } else { NONE };
        if size == 0 {
            return Err(refused(0, p.tokens[p.pos].span));
        }
        let checked = &p.view_tokens.get().unwrap().2;
        let checkpoint = self.f;
        let initial_rows = std::env::var_os("CS_VIEW_TRACE").map(|_| self.rows.clone());
        let r = loop {
            let attempt = initial_rows
                .as_ref()
                .map(|_| (self.rows.clone(), self.dst.len(), self.events.len()));
            let r = view_ffi::cs_view_packed_step(
                checked.get(),
                op,
                p.pos.try_into().unwrap(),
                &self.tokens,
                &self.text,
                &mut self.f,
                &mut self.rows,
                &self.keys,
                &self.names,
                self.context.as_bytes(),
                &mut self.dst,
                &mut self.events,
            )
            .unwrap();
            #[cfg(cs_view_audit)]
            hit_view(op);
            if r.status != 0 && r.status < 100 {
                // No child, cursor, or CST commits until a complete step.
                // K returns the next size only for retryable scratch failures.
                let n = r.value as usize;
                match r.status {
                    3 if n > self.events.len() => self.events.resize(n, 0),
                    4 if n > self.rows.len() => self.rows.resize(n, 0),
                    6 if n > self.dst.len() => self.dst.resize(n, 0),
                    _ => return Err(refused(r.status, p.tokens[p.pos].span)),
                }
                if let Some((rows, dst, events)) = attempt {
                    if let Some(t) = Trace::begin(
                        op,
                        view_index(p.pos),
                        &self.tokens,
                        &self.text,
                        &checkpoint,
                        &rows,
                        &self.keys,
                        &self.names,
                        self.context.as_bytes(),
                    ) {
                        t.refused(dst, events, r.status)
                    }
                }
                checked.set(true);
                self.f = checkpoint;
                continue;
            }
            checked.set(true);
            break r;
        };
        if let Some(mut pre_rows) = initial_rows {
            pre_rows.resize(self.rows.len(), 0);
            if let Some(t) = Trace::begin(
                op,
                view_index(p.pos),
                &self.tokens,
                &self.text,
                &checkpoint,
                &pre_rows,
                &self.keys,
                &self.names,
                self.context.as_bytes(),
            ) {
                t.finish(
                    r.status,
                    r.value,
                    &self.f,
                    &self.rows,
                    &self.dst,
                    &self.events,
                )
            }
        }
        p.pos = self.f[2] as usize;
        if let Some(s) = &mut p.cst {
            for e in self.events.chunks_exact(4).take(self.f[6] as usize) {
                s.record(e[0], e[1], event(e[2]));
            }
        }
        if self.f[10] != NONE {
            p.names
                .names
                .insert(self.span(p, self.f[1]), self.span(p, self.f[10]));
        }
        Ok((r.status, r.value))
    }
    fn span(&self, p: &Parser<'_>, id: u32) -> Span {
        p.tokens[id as usize].span
    }
    fn name(&self, id: u32) -> String {
        let at = id as usize * 11;
        std::str::from_utf8(&self.text[self.tokens[at + 6] as usize..self.tokens[at + 7] as usize])
            .unwrap()
            .into()
    }
    fn output(&self) -> String {
        String::from_utf8(self.dst[..self.f[3] as usize].to_vec()).unwrap()
    }
    fn error(
        &self,
        p: &Parser<'_>,
        code: u32,
        id: u32,
        attrs: &[Attr],
        child: Option<Span>,
    ) -> SyntaxError {
        let mut span = match (code, id) {
            (410, _) if !attrs.is_empty() => attrs[id as usize].span,
            (_, NONE) => child.unwrap(),
            _ => self.span(p, id),
        };
        if self.f[4] != NONE {
            span.end_col = self.span(p, self.f[4]).end_col
        }
        SyntaxError {
            id: diagnostic(code),
            span,
            message: self.output(),
        }
    }
}
impl Parser<'_> {
    pub(super) fn record_extent(&mut self, span: Span) {
        #[cfg(cs_view_audit)]
        if skip_view(31) {
            return;
        }
        let tokens = self.view_tokens.get().map_or_else(
            || {
                Loan::new(self)
                    .expect("extent document exceeds view ABI")
                    .tokens
            },
            |v| v.0.clone(),
        );
        let id = view_ffi::cs_view_end(&tokens, view_index(self.pos)).unwrap();
        #[cfg(cs_view_audit)]
        hit_view(31);
        self.names
            .extents
            .insert(span, self.tokens.get(id as usize).map_or(span, |t| t.span));
    }
    pub(super) fn parts_section(&mut self) -> R<Vec<PartDecl>> {
        let mut l = Loan::new(self)?;
        let (s, k) = l.step(self, 1)?;
        if s != 0 {
            return Err(l.error(self, s, k, &[], None));
        }
        Ok(l.rows
            .chunks_exact(3)
            .take(k as usize)
            .map(|r| PartDecl {
                name: l.name(r[0]),
                span: l.span(self, r[0]),
                groups: (r[1]..r[2])
                    .map(|id| (l.name(id), l.span(self, id)))
                    .collect(),
            })
            .collect())
    }
    pub(super) fn theme(&mut self, file: &mut File) -> R<()> {
        let mut l = Loan::new(self)?;
        if let Some(t) = &file.theme {
            l.previous(t.span)
        }
        let mut values = Vec::new();
        loop {
            let (s, k) = l.step(self, 2)?;
            match s {
                101 => {
                    let e = self.expr()?;
                    l.f[5] = tag(&e);
                    values.push(e);
                }
                0 => {
                    assert_eq!(values.len(), k as usize);
                    let entries = values
                        .into_iter()
                        .zip(&l.rows)
                        .map(|(value, &id)| Attr {
                            name: l.name(id),
                            span: l.span(self, id),
                            value,
                            written: true,
                        })
                        .collect();
                    file.theme = Some(ThemeDecl {
                        entries,
                        span: l.span(self, l.f[1]),
                    });
                    return Ok(());
                }
                _ => return Err(l.error(self, s, k, &[], values.last().map(Expr::span))),
            }
        }
    }
    pub(super) fn color_profile(&mut self, file: &mut File) -> R<()> {
        let mut l = Loan::new(self)?;
        let (s, k) = l.step(self, 3)?;
        if s != 102 {
            return Err(l.error(self, s, k, &[], None));
        }
        l.context = l.output();
        let attrs = self.literal_line(&l.context)?;
        l.attrs(&attrs);
        l.f[7] = view_index(file.color_profiles.len());
        l.rows.resize(file.color_profiles.len() * 2, 0);
        for (i, c) in file.color_profiles.iter().enumerate() {
            l.key(&c.name);
            l.rows[2 * i] = c.span.line;
            l.rows[2 * i + 1] = c.span.col;
        }
        let (s, k) = l.step(self, 3)?;
        if s != 0 {
            return Err(l.error(self, s, k, &attrs, None));
        }
        file.color_profiles.push(ColorProfileDecl {
            name: l.context[l.f[11] as usize..].into(),
            attrs,
            span: l.span(self, l.f[1]),
        });
        Ok(())
    }
    pub(super) fn decoration(&mut self) -> R<StyleDecl> {
        self.style_loan(4)
    }
    pub(super) fn atom(&mut self) -> R<StyleDecl> {
        self.style_loan(5)
    }
    fn style_loan(&mut self, op: u32) -> R<StyleDecl> {
        let mut l = Loan::new(self)?;
        let mut attrs = vec![];
        loop {
            l.attrs(&attrs);
            let (s, k) = l.step(self, op)?;
            match s {
                0 => {
                    return Ok(StyleDecl {
                        name: l.name(l.f[10]),
                        attrs,
                        span: l.span(self, l.f[1]),
                        base: None,
                        params: vec![],
                        reduced_motion: vec![],
                    });
                }
                102 | 106 => {
                    if k > 0 {
                        l.context = l.output()
                    }
                    if s == 102 {
                        attrs.extend(self.literal_line(&l.context)?)
                    }
                }
                105 => self.state_part(&l.output(), true, &mut attrs)?,
                _ => return Err(l.error(self, s, k, &attrs, None)),
            }
        }
    }
    pub(super) fn keyframes_decl(&mut self) -> R<KeyframesDecl> {
        let mut l = Loan::new(self)?;
        let mut values = vec![];
        let count = loop {
            let (s, k) = l.step(self, 6)?;
            match s {
                0 => break k,
                103 => {
                    let value = self.attr_value()?;
                    let value = self.apply_physical_unit(value)?;
                    self.unquoted_unit(&l.name(k), &value)?;
                    l.f[5] = tag(&value);
                    values.push(value);
                }
                _ => return Err(l.error(self, s, k, &[], None)),
            }
        };
        let mut values = values.into_iter();
        let mut words = l.rows.iter().copied();
        let mut frames = vec![];
        for _ in 0..count {
            let a = words.next().unwrap();
            let b = words.next().unwrap();
            let span = l.span(self, words.next().unwrap());
            let selectors = (0..a)
                .map(|_| {
                    let _token = words.next().unwrap();
                    let lo = words.next().unwrap() as u64;
                    let hi = words.next().unwrap() as u64;
                    f64::from_bits(lo | (hi << 32))
                })
                .collect();
            let attrs = words
                .by_ref()
                .take(b as usize)
                .map(|id| Attr {
                    name: l.name(id),
                    value: values.next().unwrap(),
                    span: l.span(self, id),
                    written: true,
                })
                .collect();
            frames.push(KeyframeDecl {
                selectors,
                attrs,
                span,
            });
        }
        Ok(KeyframesDecl {
            name: l.name(l.f[10]),
            frames,
            span: l.span(self, l.f[1]),
        })
    }
    pub(super) fn at_state(&self) -> bool {
        self.view_probe(8)
    }
    pub(super) fn at_part(&self) -> bool {
        self.view_probe(7)
    }
    fn view_probe(&self, op: u32) -> bool {
        let mut ts = [0u32; 22];
        let mut text = Vec::new();
        for (a, t) in ts.chunks_exact_mut(11).zip(self.tokens[self.pos..].iter()) {
            a[0] = kind(&t.kind);
            a[6] = view_index(text.len());
            if let TokenKind::Punct(s) = t.kind {
                text.extend(s.as_bytes())
            }
            a[7] = view_index(text.len());
        }
        #[cfg(cs_view_audit)]
        if skip_view(op + 25) {
            return false;
        }
        let answer = view_ffi::cs_view_probe(op, &ts, &text).unwrap();
        #[cfg(cs_view_audit)]
        hit_view(op + 25);
        answer
    }
    pub(super) fn part(&mut self, owner: &str, literal: bool, attrs: &mut Vec<Attr>) -> R<()> {
        self.nested_loan(7, owner, literal, attrs)
    }
    pub(super) fn state_part(
        &mut self,
        owner: &str,
        literal: bool,
        attrs: &mut Vec<Attr>,
    ) -> R<()> {
        self.nested_loan(8, owner, literal, attrs)
    }
    fn nested_loan(&mut self, op: u32, owner: &str, literal: bool, attrs: &mut Vec<Attr>) -> R<()> {
        let mut l = Loan::new(self)?;
        l.f[7] = literal as u32;
        l.context = owner.into();
        let mut declared = vec![];
        let mut published = 0;
        loop {
            l.attrs(attrs);
            for a in &declared[published..] {
                let a: &Attr = a;
                l.key(&a.name)
            }
            let (s, k) = l.step(self, op)?;
            match s {
                0 => return Ok(()),
                102 | 104 => {
                    let mut child = |p: &mut Self| {
                        if s == 102 {
                            declared.extend(p.literal_line(&l.output())?);
                        } else {
                            p.attr_line(&mut vec![], &mut declared, true, None)?;
                        }
                        Ok(())
                    };
                    if k == 2 {
                        self.discarding(child)?
                    } else {
                        child(self)?
                    }
                }
                107 => {
                    let mut a = declared[published].clone();
                    a.name = l.output();
                    attrs.push(a);
                    published += 1;
                }
                410 => {
                    return Err(SyntaxError {
                        id: diagnostic(s),
                        message: l.output(),
                        span: declared[published].span,
                    });
                }
                _ => return Err(l.error(self, s, k, &[], None)),
            }
        }
    }
}

// Wire format for the design group's postorder visitor.
fn leaves(e: &Expr) -> (bool, Vec<&Expr>) {
    fn project<'a>(
        e: &'a Expr,
        values: &mut Vec<&'a Expr>,
        input: &mut Vec<u32>,
        names: &mut Tape,
    ) -> u32 {
        let row = match e {
            Expr::Ternary(_, a, b, _)
            | Expr::Match {
                some: a, none: b, ..
            } => [
                1,
                0,
                project(a, values, input, names),
                project(b, values, input, names),
            ],
            Expr::Let {
                name, value, body, ..
            } => {
                names.text(name);
                [
                    2,
                    names.finish(),
                    project(value, values, input, names),
                    project(body, values, input, names),
                ]
            }
            Expr::Ident(n, _) => {
                names.text(n);
                [3, names.finish(), 0, 0]
            }
            Expr::Number(..) => [0, 2, 0, 0],
            _ => [0, 0, 0, 0],
        };
        input.extend(row);
        values.push(e);
        word(values.len() - 1)
    }
    let mut values = vec![];
    let mut input = vec![];
    let mut names = Tape::default();
    project(e, &mut values, &mut input, &mut names);
    let mut size = values.len().saturating_mul(5).min(u32::MAX as usize);
    loop {
        let mut ids = vec![0; size];
        let n = k::cl_rows_leaf_order(
            &names.cells,
            &names.ends,
            &input,
            &mut vec![0; names.ends.len()],
            &mut vec![0; input.len()],
            &mut vec![0; size],
            &mut ids,
        )
        .unwrap();
        assert_ne!(n, u64::MAX);
        if n == u32::MAX as u64 {
            assert!(
                size < u32::MAX as usize,
                "leaf projection exceeds ABI limit"
            );
            size = size.saturating_mul(2).min(u32::MAX as usize);
            continue;
        }
        return (
            n >> 32 != 0,
            ids[..low_word(n) as usize]
                .iter()
                .map(|&i| values[i as usize])
                .collect(),
        );
    }
}

#[derive(Default)]
struct Packet {
    text: Vec<u8>,
    ends: Vec<u32>,
    styles: Vec<u8>,
    meta: Vec<u32>,
    roots: u32,
    prefix: usize,
    groups: Vec<u32>,
}
impl Packet {
    fn push(&mut self, s: &str) {
        self.text.extend(s.as_bytes());
        self.ends.push(word(self.text.len()));
    }
    fn new(touched: &[&str], folded: &forma::Folding) -> Self {
        let mut p = Self::default();
        for t in touched {
            p.push(t);
        }
        p.roots = word(touched.len());
        for t in &folded.tokens {
            p.push(&t.name);
            for n in &t.names {
                p.push(n);
            }
            p.groups.push(word(p.ends.len()));
            for n in &t.bases {
                p.push(n);
            }
            p.groups.push(word(p.ends.len()));
        }
        p.prefix = p.ends.len();
        p
    }
    fn literal(&mut self, e: &Expr) {
        for v in leaves(e).1 {
            if let Expr::Str(s, _) = v {
                self.push(s);
            }
        }
    }
    fn row(&mut self, r: &Row) {
        let a = &r.attr;
        let styles = style_ids(a);
        self.literal(&a.value);
        for f in r.fonts.iter() {
            for attr in &f.attrs {
                self.literal(&attr.value);
            }
        }
        let mut flags = u32::from(r.fonts.is_some()) + 2 * u32::from(r.computed.is_some());
        if k::cl_rows_expanded(a.name.as_bytes(), target(a)).unwrap() {
            for i in 0..styles.len() {
                match component(a, i) {
                    Ok(v) => self.literal(&v),
                    Err(_) => {
                        flags |= 4;
                        break;
                    }
                }
            }
        }
        self.styles.extend(styles);
        self.meta
            .extend([flags, word(self.styles.len()), word(self.ends.len())]);
    }
    fn select(self, stale: bool) -> Vec<u32> {
        let mut dst = vec![0; self.meta.len() / 3];
        let n = k::cl_rows_folded(
            1,
            &self.text,
            &self.ends,
            self.roots,
            &self.groups,
            stale,
            &self.styles,
            &self.meta,
            &mut vec![0; self.prefix],
            &mut vec![0; self.prefix.checked_mul(2).unwrap()],
            &mut vec![0; self.prefix],
            &mut vec![0; self.text.len() + 1],
            &mut dst,
        )
        .unwrap();
        assert_ne!(n, u32::MAX);
        dst.truncate(n as usize);
        dst
    }
}
impl Left {
    /// Whether a touched token reaches a use outside the row map.
    pub fn reaches(&self, touched: &[&str], folded: &forma::Folding) -> bool {
        let mut p = Packet::new(touched, folded);
        for n in self.words.iter().chain(&self.roles) {
            p.push(n);
        }
        p.meta
            .extend([8 + 2 * u32::from(self.computed), 0, word(p.ends.len())]);
        !p.select(false).is_empty()
    }
}

fn component(a: &Attr, i: usize) -> Result<Expr, LowerError> {
    match k::cl_rows_component(target(a), word(i), word(crate::tags::rows(a).len())).unwrap() {
        1 => crate::values::flex_component(&a.value, i),
        2 => crate::shorthands::component(&a.value, &a.name, i),
        _ => unreachable!(),
    }
}

// Binding and type providers are the original sibling modules. Each request
// lends them exactly one context and scope. No result outlives that context.
struct Quiet {
    inherited: Vec<u8>,
    cx: LowerCx,
}
impl Refusals for Quiet {
    fn push(&mut self, _: LowerError) {}
    fn span(&self, _: &Origin, _: u32, _: u32) -> Span {
        Span::default()
    }
}
impl Sink for Quiet {
    fn said(&self, _: Span, _: &str) -> bool {
        false
    }
    fn plan(&mut self, _: &[ThemeEntry], _: &forma::Folding) {}
    fn stacks(&mut self, entries: &[ThemeEntry]) -> Vec<String> {
        let mut pool = Vec::new();
        let mut strings = Tape::default();
        let mut input = Vec::new();
        let mut tuples = Vec::new();
        let mut spans = Vec::new();
        for entry in entries {
            let name = pool.len();
            pool.push(&entry.name);
            pool.extend(entry.role.iter());
            let default = pool.len();
            pool.push(&entry.value);
            for slice in &entry.slices {
                tuples.push(word(pool.len()));
                pool.push(slice);
            }
            input.extend([
                u32::from(entry.inherited),
                word(name),
                entry.role.as_ref().map_or(u32::MAX, |_| word(name + 1)),
                word(default),
                entry.kind as u32,
                word(spans.len()),
                word(tuples.len()),
            ]);
            spans.push(entry.span);
        }
        for text in &pool {
            strings.text(text);
            strings.finish();
        }
        let ids = strings.ids();
        let sites = locations(&spans).ids();
        for row in input.chunks_exact_mut(7) {
            for id in &mut row[1..4] {
                if *id != u32::MAX {
                    *id = ids[*id as usize];
                }
            }
            row[5] = sites[row[5] as usize];
        }
        for id in &mut tuples {
            *id = ids[*id as usize];
        }
        let mut dst = vec![0; entries.len()];
        self.inherited.resize(entries.len(), 0);
        let n =
            k::cl_rows_theme(1, &input, &tuples, u32::MAX, &mut self.inherited, &mut dst).unwrap();
        assert_eq!(n, word(entries.len()));
        dst.into_iter()
            .map(|id| pool[id as usize].clone())
            .collect()
    }
    fn cx(&mut self) -> &mut LowerCx {
        &mut self.cx
    }
}

struct Verdicts {
    after: Vec<u32>,
    passed: Vec<u8>,
    errors: Vec<Option<LowerError>>,
}

// The checker issues exactly one request per call. The cursor and
// replies retain the same ordinals across the full provider dialogue.
fn ask<'a>(
    cx: &LowerCx,
    r: &'a Row,
    inherited: bool,
    generation: u64,
    ordinal: u32,
    catalogs: &Catalogs<'a>,
    spans: &mut Vec<Span>,
    result: &mut Verdicts,
) {
    let a = &r.attr;
    let mut uses = vec![];
    let within = (0..r.within.as_ref().map_or(0, |w| word(w.len()))).collect::<Vec<_>>();
    let scope = contract_types::Scope::default();
    let shapes = contract_types::Shapes::default();
    let ids = crate::tags::rows(a);
    let styles = ids.iter().map(|id| *id as u8).collect::<Vec<_>>();
    let target_id = target(a);
    let mut cursor = [0; 12];
    let mut reply = vec![];
    let mut diagnostic = None;
    loop {
        let op = k::cl_rows_ask(
            generation,
            word(generation as usize),
            ordinal,
            target_id,
            inherited,
            r.fonts.is_some(),
            r.computed.is_some(),
            a.name.as_bytes(),
            &within,
            &styles,
            &reply,
            &mut cursor,
            &mut result.after,
            &mut result.passed,
        )
        .unwrap();
        let input = cursor[9] as usize;
        let part = cursor[7] as usize;
        let selected = if cursor[5] == u64::from(u32::MAX) {
            &[][..]
        } else {
            &uses[..]
        };
        let answer: Result<u32, LowerError> = match op {
            11 => {
                if cursor[10] != u64::from(u32::MAX) {
                    assert_eq!(cursor[11], u64::from(ordinal));
                    result.errors[cursor[10] as usize] = Some(diagnostic.take().unwrap());
                }
                return;
            }
            8 | 9 => {
                let f = if op == 8 {
                    &r.within.as_ref().unwrap()[input]
                } else {
                    r.fonts.as_ref().unwrap()
                };
                crate::fonts::font_uses(
                    &f.attrs,
                    |name| measure(cx, name),
                    |name| {
                        catalogs
                            .borrow_mut()
                            .entry(Arc::as_ptr(&f.declared))
                            .or_insert_with(|| Families::new(generation, &f.declared))
                            .lookup(name)
                    },
                )
                .map(|list| {
                    if op == 9 {
                        uses = list;
                    }
                    word(input)
                })
            }
            10 => Ok(u32::from(leaves(&a.value).0)),
            2 | 3 => {
                let f = r.fonts.as_ref().unwrap();
                let kind = if op == 2 {
                    forma::Kind::Type
                } else {
                    forma::Kind::Family
                };
                crate::type_tokens::tokens_named(
                    cx,
                    a,
                    kind,
                    selected,
                    &f.declared.fonts,
                    f.children,
                )
                .map(|r| u32::from(r.is_some()))
            }
            4 => component(a, part).and_then(|value| {
                assert_eq!(ids[part] as usize, input);
                let attr = Attr { value, ..a.clone() };
                style_value(
                    cx,
                    &attr,
                    &[ids[part]],
                    &literal_ty(&attr.value),
                    selected,
                    &scope,
                    &shapes,
                )
                .map(|_| 0)
            }),
            5 => {
                let (ty, t) = r.computed.as_ref().unwrap();
                style_value(cx, a, &ids, ty, selected, &t.scope, &t.shapes).map(|_| 0)
            }
            6 | 7 => {
                let ty = if op == 6 { Ty::Number } else { Ty::String };
                style_value(cx, a, &ids, &ty, selected, &scope, &shapes).map(|_| 0)
            }
            _ => panic!("invalid row request {op}"),
        };
        let none = u64::from(u32::MAX);
        let (value, error, span) = match answer {
            Ok(value) => (u64::from(value), none, none),
            Err(_) if op == 8 || op == 9 => (0, u64::from(ordinal), none),
            Err(e) => {
                let e = super::shown_errors(cx, vec![e]).remove(0);
                let span = word(spans.len());
                spans.push(e.span);
                diagnostic = Some(e);
                (0, u64::from(ordinal), u64::from(span))
            }
        };
        reply.clear();
        reply.extend([u64::from(op), cursor[3], value, error, span]);
    }
}

fn provider(
    design: &forma::Design,
    folded: Option<&forma::Folding>,
    rows: &[Row],
    ids: &[u32],
    exprs: &[(String, bool)],
    params: &[crate::params::ParamToken],
    spans: &mut Vec<Span>,
) -> Option<Verdicts> {
    let mut d = design.clone();
    let origin = Origin::Inline(vec![]);
    let mut sink = Quiet {
        inherited: vec![],
        cx: LowerCx::default(),
    };
    let profiled = profiles(&mut sink, &mut d, &origin);
    let fresh;
    let (folding, names) =
        if k::cl_rows_refold(folded.is_some(), !exprs.is_empty(), !profiled.is_empty()).unwrap() {
            let (f, names) = check_preview(&d, exprs)?;
            fresh = f;
            (&fresh, names)
        } else {
            (folded.unwrap(), Vec::new())
        };
    sink.cx.shown = params.to_vec();
    sink.cx.params = params.to_vec();
    let (entries, _scope) = bind(&mut sink, folding, &names, &profiled, &origin);
    let dials = super::inherit::selected_dials(&entries, &sink.inherited);
    let mut result = Verdicts {
        after: vec![u32::MAX; rows.len()],
        passed: vec![0; rows.len()],
        errors: vec![None; rows.len()],
    };
    let catalogs = Catalogs::default();
    let generation = if folded.is_some() { 1 } else { 2 };
    for &id in ids {
        let r = &rows[id as usize];
        let skip = super::inherit::unsaid(
            &dials,
            &r.attr,
            #[cfg(test)]
            &entries,
        );
        ask(
            &sink.cx,
            r,
            skip,
            generation,
            id,
            &catalogs,
            spans,
            &mut result,
        );
    }
    Some(result)
}

/// Rows that passed before the write and fail after it.
pub fn check(
    rows: &[Row],
    touched: &[&str],
    after: &forma::Design,
    folded: &forma::Folding,
    before: impl FnOnce() -> Option<forma::Design>,
    exprs: &[(String, bool)],
    params: &[crate::params::ParamToken],
) -> Vec<Broken> {
    query(rows, touched, after, folded, Some(before), exprs, params).unwrap_or_default()
}
/// First certain refusal in build order.
pub fn first_failing(
    rows: &[Row],
    touched: &[&str],
    after: &forma::Design,
    folded: &forma::Folding,
    exprs: &[(String, bool)],
    params: &[crate::params::ParamToken],
) -> Option<Broken> {
    query(
        rows,
        touched,
        after,
        folded,
        None::<fn() -> Option<forma::Design>>,
        exprs,
        params,
    )?
    .into_iter()
    .next()
}
fn query(
    rows: &[Row],
    touched: &[&str],
    design: &forma::Design,
    folded: &forma::Folding,
    before: Option<impl FnOnce() -> Option<forma::Design>>,
    exprs: &[(String, bool)],
    params: &[crate::params::ParamToken],
) -> Option<Vec<Broken>> {
    let mut packet = Packet::new(touched, folded);
    let mut spans = vec![];
    let mut places = vec![];
    for (i, r) in rows.iter().enumerate() {
        packet.row(r);
        for p in &r.places {
            let j = word(spans.len());
            spans.extend([p.row, p.at, p.literal]);
            places.extend([
                word(i),
                j + 0,
                j + 1,
                j + 2,
                word(p.element),
                word(p.order),
                word(p.index),
            ]);
        }
    }
    let first_fonts = k::cl_rows_snapshot(&packet.meta).unwrap();
    assert_ne!(first_fonts, u32::MAX - 1);
    let stale = first_fonts != u32::MAX
        && rows[first_fonts as usize]
            .fonts
            .as_ref()
            .unwrap()
            .declared
            .stale();
    let ids = packet.select(stale);
    let first = before.is_none();
    if k::cl_rows_request(first, stale, word(ids.len()), &[]).unwrap() == 0 {
        return None;
    }
    let Verdicts {
        mut after, errors, ..
    } = provider(design, Some(folded), rows, &ids, exprs, params, &mut spans)?;
    let sites = locations(&spans);
    let mut previous = vec![0; rows.len()];
    let request = k::cl_rows_review(
        first,
        stale,
        word(ids.len()),
        &sites.cells,
        &sites.ends,
        &mut vec![0; spans.len()],
        &mut after,
        &mut places,
        &mut previous,
    )
    .unwrap();
    assert_ne!(request, u64::MAX);
    let coords = spans
        .iter()
        .flat_map(|s| [s.source_id, s.line, s.col, s.end_col])
        .collect::<Vec<_>>();
    let mut dst = vec![0; 2 * (places.len() / 7)];
    let count = match low_word(request) {
        2 => {
            let prior = before.unwrap()()?;
            let ids = &previous[..(request >> 32) as usize];
            let passed = provider(&prior, None, rows, ids, exprs, params, &mut vec![])?.passed;
            k::cl_rows_check(&after, &places, &coords, &passed, &mut dst).unwrap()
        }
        3 => k::cl_rows_first_failing(&after, &places, &coords, stale, &mut dst).unwrap(),
        _ => return None,
    };
    assert_ne!(count, u32::MAX, "invalid failure projection");
    Some(messages(
        rows,
        errors,
        &places,
        &spans,
        &coords,
        &dst[..count as usize * 2],
    ))
}

struct Names {
    pool: Vec<String>,
    hit: Vec<u8>,
}
impl Names {
    fn new(touched: &[&str], folded: &forma::Folding) -> Self {
        let mut pool = vec![];
        let roots: Vec<_> = touched
            .iter()
            .map(|t| intern(&mut pool, t.to_string()))
            .collect();
        let mut edges = vec![];
        for t in &folded.tokens {
            let by = intern(&mut pool, t.name.clone());
            for n in t.names.iter().chain(&t.bases) {
                edges.extend([intern(&mut pool, n.clone()), by]);
            }
        }
        let mut hit = vec![0; pool.len()];
        assert_ne!(
            k::cl_rows_reach(&roots, &edges, &mut hit).unwrap(),
            u32::MAX
        );
        Self { pool, hit }
    }
    fn name(&self, s: &str) -> u32 {
        self.pool.iter().position(|v| v == s).map_or(u32::MAX, word)
    }
}
impl Left {
    /// Whether a touched token reaches a use outside the row map.
    pub fn reaches(&self, touched: &[&str], folded: &forma::Folding) -> bool {
        let names = Names::new(touched, folded);
        let ids = |set: &std::collections::BTreeSet<String>| {
            set.iter().map(|n| names.name(n)).collect::<Vec<_>>()
        };
        k::cl_rows_left_reaches(
            self.computed,
            &names.hit,
            &ids(&self.words),
            &ids(&self.roles),
        )
        .unwrap()
    }
}

fn component(a: &Attr, i: usize) -> Result<Expr, LowerError> {
    match k::cl_rows_component(target(a), word(i), word(crate::tags::rows(a).len())).unwrap() {
        1 => crate::values::flex_component(&a.value, i),
        2 => crate::shorthands::component(&a.value, &a.name, i),
        _ => unreachable!(),
    }
}

fn select(names: &Names, r: &Row, stale: bool) -> bool {
    let mut leaves = vec![];
    let mut components = vec![];
    let mut unbound = false;
    let a = &r.attr;
    let styles = style_ids(a);
    if k::cl_rows_expanded(a.name.as_bytes(), target(a)).unwrap() {
        for i in 0..styles.len() {
            match component(a, i) {
                Ok(v) => components.push(v),
                Err(_) => {
                    unbound = true;
                    break;
                }
            }
        }
    }
    for v in std::iter::once(&a.value)
        .chain(
            r.fonts
                .iter()
                .flat_map(|f| f.attrs.iter().map(|a| &a.value)),
        )
        .chain(&components)
    {
        super::leaves(v, &mut vec![], &mut leaves);
    }
    let mut words = vec![];
    for v in leaves {
        if let Expr::Str(s, _) = v {
            words.extend(scan::words(s).map(|name| names.name(name)));
        }
    }
    k::cl_rows_reached(
        stale,
        r.fonts.is_some(),
        r.computed.is_some(),
        unbound,
        &styles,
        &names.hit,
        &words,
    )
    .unwrap()
}

// Binding and type providers are the original sibling modules. Each request
// lends them exactly one context and scope. No result outlives that context.
struct Quiet {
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
        entries.iter().map(|e| e.value.clone()).collect()
    }
    fn cx(&mut self) -> &mut LowerCx {
        &mut self.cx
    }
}

fn ask(cx: &LowerCx, r: &Row, inherited: bool) -> Result<bool, LowerError> {
    let a = &r.attr;
    let mut uses = vec![];
    let mut unread = false;
    if !inherited {
        for f in r.within.iter().flat_map(|w| w.iter()).chain(r.fonts.iter()) {
            match crate::fonts::font_use(cx, &f.declared.fonts, &f.attrs) {
                Err(_) => {
                    unread = true;
                    break;
                }
                Ok(u) => uses = u,
            }
        }
        if r.fonts.is_none() {
            uses.clear();
        }
    }
    let mut leaves = vec![];
    super::leaves(&a.value, &mut vec![], &mut leaves);
    let numeric = leaves.iter().all(|v| matches!(v, Expr::Number(..)));
    let scope = contract_types::Scope::default();
    let shapes = contract_types::Shapes::default();
    let ids = crate::tags::rows(a);
    let op = k::cl_rows_judge(
        a.name.as_bytes(),
        target(a),
        inherited,
        unread,
        r.fonts.is_some(),
        r.computed.is_some(),
        numeric,
    )
    .unwrap();
    match op {
        0 => return Ok(true),
        1 => return Ok(false),
        2 | 3 => {
            let f = r.fonts.as_ref().unwrap();
            let kind = if op == 2 {
                forma::Kind::Type
            } else {
                forma::Kind::Family
            };
            return crate::type_tokens::tokens_named(
                cx,
                a,
                kind,
                if op == 2 { &uses } else { &[] },
                &f.declared.fonts,
                f.children,
            )
            .map(|r| r.is_some());
        }
        4 => {
            for (i, id) in ids.iter().enumerate() {
                let part = Attr {
                    value: component(a, i)?,
                    ..a.clone()
                };
                crate::values::check_style_value(
                    cx,
                    &part,
                    &[*id],
                    &literal_ty(&part.value),
                    &uses,
                    &scope,
                    &shapes,
                )?;
            }
        }
        5 => {
            let (ty, t) = r.computed.as_ref().unwrap();
            crate::values::check_style_value(cx, a, &ids, ty, &uses, &t.scope, &t.shapes)?;
        }
        6 | 7 => {
            let ty = if op == 6 { Ty::Number } else { Ty::String };
            crate::values::check_style_value(cx, a, &ids, &ty, &uses, &scope, &shapes)?;
        }
        _ => unreachable!(),
    }
    Ok(true)
}

type Verdict = Result<bool, LowerError>;
fn provider(
    design: &forma::Design,
    folded: Option<&forma::Folding>,
    rows: &[Row],
    ids: &[u32],
    exprs: &[(String, bool)],
    params: &[crate::params::ParamToken],
) -> Option<Vec<Verdict>> {
    let mut d = design.clone();
    let origin = Origin::Inline(vec![]);
    let mut sink = Quiet {
        cx: LowerCx::default(),
    };
    let profiled = profiles(&mut sink, &mut d, &origin);
    let mut synthetic: Vec<_> = exprs
        .iter()
        .map(|(s, b)| scan::Synthetic {
            expr: s.clone(),
            strict: *b,
            span: Span::default(),
        })
        .collect();
    let fresh;
    let folding = if k::cl_rows_refold(
        folded.is_some(),
        !synthetic.is_empty(),
        !profiled.is_empty(),
    )
    .unwrap()
    {
        fresh = fold(&d, &mut synthetic, &mut |_, _| {})?;
        &fresh
    } else {
        folded.unwrap()
    };
    sink.cx.shown = params.to_vec();
    sink.cx.params = params.to_vec();
    let names = synthetic.into_iter().map(|s| s.expr).collect::<Vec<_>>();
    let (entries, _scope) = bind(&mut sink, folding, &names, &profiled, &origin);
    let dials = super::inherit::dials(&entries);
    Some(
        ids.iter()
            .map(|&id| {
                let r = &rows[id as usize];
                let skip = super::inherit::unsaid(
                    &dials,
                    &r.attr,
                    #[cfg(test)]
                    &entries,
                );
                ask(&sink.cx, r, skip).map_err(|e| super::shown_errors(&sink.cx, vec![e]).remove(0))
            })
            .collect(),
    )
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
    let names = Names::new(touched, folded);
    let stale = rows
        .iter()
        .find_map(|r| r.fonts.as_ref())
        .is_some_and(|f| f.declared.stale());
    let mut spans = vec![];
    let mut places = vec![];
    let mut ids = vec![];
    for (i, r) in rows.iter().enumerate() {
        if select(&names, r, stale) {
            ids.push(word(i));
        }
        for p in &r.places {
            places.extend([
                word(i),
                intern(&mut spans, p.row),
                intern(&mut spans, p.at),
                intern(&mut spans, p.literal),
                word(p.element),
                word(p.order),
                word(p.index),
            ]);
        }
    }
    let first = before.is_none();
    if k::cl_rows_request(first, stale, word(ids.len()), &[]).unwrap() == 0 {
        return None;
    }
    let mut errors = vec![None; rows.len()];
    let mut after = vec![u32::MAX; rows.len()];
    for (&id, v) in ids
        .iter()
        .zip(provider(design, Some(folded), rows, &ids, exprs, params)?)
    {
        after[id as usize] = match v {
            Ok(true) => u32::MAX - 1,
            Ok(false) => u32::MAX - 2,
            Err(e) => {
                let span = intern(&mut spans, e.span);
                errors[id as usize] = Some(e);
                span
            }
        };
    }
    let coords = spans
        .iter()
        .flat_map(|s| [s.source_id, s.line, s.col, s.end_col])
        .collect::<Vec<_>>();
    let mut dst = vec![0; 2 * (places.len() / 7)];
    let count = match k::cl_rows_request(first, stale, word(ids.len()), &after).unwrap() {
        2 => {
            let prior = before.unwrap()()?;
            let mut ids = vec![0; rows.len()];
            let n = k::cl_rows_before(&after, &places, &mut ids).unwrap();
            ids.truncate(n as usize);
            let mut passed = vec![0; rows.len()];
            for (&id, v) in ids
                .iter()
                .zip(provider(&prior, None, rows, &ids, exprs, params)?)
            {
                passed[id as usize] = u8::from(matches!(v, Ok(true)));
            }
            k::cl_rows_check(&after, &places, &coords, &passed, &mut dst).unwrap()
        }
        3 => k::cl_rows_first_failing(&after, &places, &coords, stale, &mut dst).unwrap(),
        _ => return None,
    };
    Some(
        dst[..count as usize * 2]
            .chunks_exact(2)
            .map(|item| {
                let p = item[0] as usize * 7;
                let r = places[p] as usize;
                let row = Attr {
                    span: spans[places[p + 1] as usize],
                    ..rows[r].attr.clone()
                };
                let error = LowerError {
                    span: spans[item[1] as usize],
                    ..errors[r].clone().unwrap()
                };
                Broken { row, error }
            })
            .collect(),
    )
}

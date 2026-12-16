use crate::dr_ffi as k;
use contract_types::{Ref, Ty};

fn word(n: usize) -> u32 {
    n.try_into().unwrap()
}

// The ABI packs two independent u32 words into one u64 result.
fn low_word(pair: u64) -> u32 {
    u32::try_from(pair & u64::from(u32::MAX)).unwrap()
}

impl Place {
    /// A direct literal at one source span.
    pub fn plain(span: Span) -> Self {
        let mut p = [0; 6];
        assert_eq!(k::cl_rows_plain(0, &mut p).unwrap(), 6);
        let spans = [span];
        Self {
            row: spans[p[0] as usize],
            at: spans[p[1] as usize],
            literal: spans[p[2] as usize],
            element: p[3] as _,
            order: p[4] as _,
            index: p[5] as _,
        }
    }
}
impl Typing {
    pub(crate) fn new(scope: contract_types::Scope, shapes: contract_types::Shapes) -> Self {
        Self {
            scope: Arc::new(scope),
            shapes: Arc::new(shapes),
        }
    }
    pub(crate) fn pushed(&self, push: impl FnOnce(&mut contract_types::Scope)) -> Self {
        let mut scope = self.scope.as_ref().clone();
        push(&mut scope);
        Self {
            scope: Arc::new(scope),
            shapes: self.shapes.clone(),
        }
    }
}
impl PartialEq for Typing {
    fn eq(&self, other: &Self) -> bool {
        k::cl_rows_typing_eq(
            0,
            0,
            (!Arc::ptr_eq(&self.scope, &other.scope)) as u32,
            (!Arc::ptr_eq(&self.shapes, &other.shapes)) as u32,
        )
        .unwrap()
    }
}
impl Declared {
    pub(crate) fn new(fonts: BTreeMap<String, DeclaredFont>, files: Vec<FontFile>) -> Self {
        Self { fonts, files }
    }
    fn stale(&self) -> bool {
        self.files
            .iter()
            .enumerate()
            .any(|(i, (path, resolved, len, time))| {
                let mut request = [0; 4];
                let (mut generation, mut serial, mut error, mut data, mut length) = (0, 0, 0, 0, 0);
                for phase in 0..=2 {
                    let status = k::cl_rows_font_step(
                        1,
                        i as u64 * 2,
                        phase,
                        false,
                        generation,
                        serial,
                        error,
                        data,
                        1,
                        *len,
                        length,
                        0,
                        &mut request,
                    )
                    .unwrap();
                    match status {
                        0 => return false,
                        1 => return true,
                        3 => {}
                        _ => unreachable!(),
                    }
                    generation = request[0];
                    serial = request[1];
                    let path = [path, resolved][request[3] as usize];
                    match request[2] {
                        5 => match path.canonicalize() {
                            Ok(p) => data = u32::from(p == *resolved),
                            Err(_) => error = 1,
                        },
                        2 => match std::fs::metadata(path) {
                            Ok(m) => {
                                length = m.len();
                                data = u32::from(m.modified().ok() != *time);
                            }
                            Err(_) => error = 1,
                        },
                        _ => unreachable!(),
                    }
                }
                unreachable!()
            })
    }
}
impl Fonts {
    pub(crate) fn of(
        file: &contract_syntax::File,
        attrs: &[Attr],
        children: bool,
        declared: &Arc<Declared>,
    ) -> Option<Self> {
        let source = std::cell::OnceCell::new();
        let style = |name: &str, explicit: &[Attr]| -> Option<Vec<&Attr>> {
            let (names, decl, handles, values) = source.get_or_init(|| authored::project(file));
            let mut keys = Tape::default();
            for a in values.iter().copied().chain(explicit) {
                keys.text(&a.name);
                keys.finish();
            }
            let keys = keys.ids();
            let (fields, own) = keys.split_at(values.len());
            let mut selected = vec![0; handles.len()];
            let n = k::cl_rows_class(
                names,
                decl,
                handles,
                name.as_bytes(),
                u32::MAX,
                fields,
                own,
                &mut vec![0; decl.len() + 3],
                &mut vec![0; names.len() + 4 * file.styles.len()],
                &mut selected,
            )
            .unwrap();
            assert_ne!(n, u32::MAX);
            if n == 0 {
                return None;
            }
            Some(
                selected[..(n - 1) as usize]
                    .iter()
                    .map(|&id| values[id as usize])
                    .collect(),
            )
        };
        let mut names = String::new();
        let mut ends = Vec::with_capacity(attrs.len());
        let mut kinds = Vec::with_capacity(attrs.len());
        for a in attrs {
            names.push_str(&a.name);
            ends.push(word(names.len()));
            kinds.push(expr_kind(&a.value));
        }
        let mut selected = [0];
        let class =
            match k::cl_rows_font_class(names.as_bytes(), &ends, &kinds, &mut selected).unwrap() {
                1 => vec![],
                2 => return None,
                3 => {
                    let Expr::Ident(name, _) = &attrs[selected[0] as usize].value else {
                        unreachable!()
                    };
                    style(name, attrs)?.into_iter().cloned().collect()
                }
                4 => {
                    // Conditional pairing and side expansion belong to class::rows.
                    let a = std::cell::OnceCell::new();
                    let b = std::cell::OnceCell::new();
                    let arms = |name: &str| -> Option<&[Attr]> {
                        let slot = if a.get().is_none() { &a } else { &b };
                        let rows = style(name, &[])?.into_iter().cloned().collect::<Vec<_>>();
                        Some(slot.get_or_init(|| rows).as_slice())
                    };
                    crate::class::rows(attrs, &arms, &[]).ok()??.1
                }
                _ => unreachable!("invalid class projection"),
            };
        let attrs = class
            .into_iter()
            .chain(attrs.iter().cloned())
            .filter(|a| k::cl_rows_fonts_of(a.name.as_bytes()).unwrap())
            .collect();
        Some(Self {
            attrs,
            children,
            declared: declared.clone(),
        })
    }
}

pub(crate) fn font_row(name: &str) -> bool {
    k::cl_rows_font_row(name.as_bytes()).unwrap()
}
fn target(a: &Attr) -> u32 {
    use crate::tags::AttrTarget;
    match crate::tags::attr_valued(&a.name, &a.value) {
        Some(AttrTarget::Flex) => 4,
        Some(AttrTarget::Shorthand) => 5,
        _ => 0,
    }
}
fn style_ids(a: &Attr) -> Vec<u8> {
    crate::tags::rows(a).iter().map(|r| *r as u8).collect()
}
fn expr_kind(e: &Expr) -> u8 {
    match e {
        Expr::None(_) => 1,
        Expr::Str(..) => 2,
        Expr::Number(..) => 3,
        Expr::Ternary(..) => 4,
        Expr::Match { .. } => 5,
        Expr::Let { .. } => 6,
        Expr::Template(..) => 7,
        Expr::Ident(..) => 8,
        Expr::Member(..) => 9,
        _ => 0,
    }
}
fn syntax(e: &Expr) -> (Vec<u8>, Vec<&Expr>) {
    let mut nodes = vec![];
    let mut todo = vec![e];
    while let Some(v) = todo.pop() {
        nodes.push(v);
        match v {
            Expr::Ternary(_, a, b, _)
            | Expr::Match {
                some: a, none: b, ..
            } => {
                todo.push(b);
                todo.push(a);
            }
            Expr::Let { body, .. } => todo.push(body),
            _ => {}
        }
    }
    (nodes.iter().map(|v| expr_kind(v)).collect(), nodes)
}
pub(crate) fn kept(a: &Attr) -> Option<bool> {
    match k::cl_rows_kept(
        a.name.as_bytes(),
        target(a),
        &style_ids(a),
        &syntax(&a.value).0,
    )
    .unwrap()
    {
        0 => None,
        1 => Some(false),
        2 => Some(true),
        _ => unreachable!(),
    }
}
fn literal_ty(v: &Expr) -> Ty {
    match k::cl_rows_literal_ty(&syntax(v).0).unwrap() {
        0 => Ty::Unknown,
        1 => Ty::Option(Box::new(Ty::Unknown)),
        2 => Ty::String,
        3 => Ty::Number,
        _ => unreachable!(),
    }
}
fn reference(r: Ref) -> u8 {
    match r {
        Ref::Slot(_) => 0,
        Ref::Derive(_) => 1,
        Ref::Resource(_) => 2,
        Ref::Mutation(_) => 3,
        Ref::Action(_) => 4,
        Ref::Prop(_) => 5,
        Ref::Param(_) => 6,
        Ref::Item(_) => 7,
        Ref::Index(_) => 8,
        Ref::Bound(_) => 9,
        Ref::Local(_) => 10,
    }
}

pub(crate) fn typed(v: &Expr, typing: &Typing) -> Option<Ty> {
    let mut nodes = vec![];
    let mut pending = vec![v];
    while let Some(node) = pending.pop() {
        nodes.push(node);
        match node {
            Expr::Let {
                value: a, body: b, ..
            }
            | Expr::Ternary(_, a, b, _) => {
                pending.push(b);
                pending.push(a);
            }
            Expr::Member(obj, _, _) => pending.push(obj),
            _ => {}
        }
    }
    let kinds = nodes.iter().map(|n| expr_kind(n)).collect::<Vec<_>>();
    let mut code = vec![0; 4 * nodes.len()];
    let mut calls = vec![0; 10 * nodes.len()];
    let result = k::cl_rows_calls(&kinds, &mut code, &mut calls).unwrap();
    assert_ne!(result, u64::MAX);
    let count = low_word(result) as usize;
    let calls = &calls[..5 * count];
    let mut names = Tape::default();
    let mut ends = vec![];
    let mut loads = vec![];
    for req in calls.chunks_exact(5) {
        let e = nodes[req[1] as usize];
        match (req[0], e) {
            (10, _) => e.walk().for_each(|n| {
                if let Expr::Ident(id, _) = n {
                    loads.push(id);
                    names.text(id);
                    names.finish();
                }
            }),
            (6, Expr::Let { name, .. }) | (8, Expr::Ident(name, _)) => {
                loads.push(name);
                names.text(name);
                names.finish();
            }
            _ => {}
        }
        ends.push(word(loads.len()));
    }
    let mut hits = vec![0; loads.len()];
    let n = k::cl_rows_lexical(
        calls,
        &names.ids(),
        &ends,
        &mut vec![0; 7 + 4 * count],
        &mut vec![0; 4 * count],
        &mut hits,
    )
    .unwrap();
    assert_eq!(n, word(count + 1));
    let mut end = 0;
    let mut types: Vec<Option<Ty>> = vec![None; count + 1];

    for (i, request) in calls[..5 * count].chunks_exact(5).enumerate() {
        let start = end;
        end = ends[i] as usize;
        let e = nodes[request[1] as usize];
        let left = request[3] as usize;
        let right = request[4] as usize;
        match (request[0], e) {
            (10, _) => {
                let refs = (start..end)
                    .map(|j| {
                        if hits[j] != u32::MAX {
                            10
                        } else {
                            typing
                                .scope
                                .lookup(loads[j])
                                .map_or(255, |(r, _)| reference(r))
                        }
                    })
                    .collect::<Vec<_>>();
                if k::cl_rows_typed(&syntax(e).0, &refs).unwrap() == 0 {
                    return None;
                }
            }
            (2 | 7, _) => types[i + 1] = Some(Ty::String),
            (3, _) => types[i + 1] = Some(Ty::Number),
            (4, _) => {
                let a = types[left].take()?;
                let b = types[right].take()?;
                types[i + 1] = Some(row_types::merge(&a, &b));
            }
            (6, Expr::Let { .. }) => {
                types[hits[start] as usize].as_ref()?;
            }
            (11, _) => {}
            (8, Expr::Ident(n, _)) => {
                types[i + 1] = Some(match hits[start] {
                    u32::MAX => typing.scope.lookup(n)?.1.clone(),
                    slot => types[slot as usize].clone()?,
                })
            }
            (9, Expr::Member(_, f, _)) => {
                let obj = types[left].take()?;
                types[i + 1] = Some(typing.shapes.member(&obj, f)?.1.clone());
            }
            _ => unreachable!(),
        }
    }
    types[(result >> 32) as usize].take()
}

fn locations(spans: &[Span]) -> Tape {
    let mut keys = Tape::default();
    for s in spans {
        keys.location(*s);
        keys.finish();
    }
    keys
}

pub(crate) fn grouped(attrs: Vec<Said>) -> Vec<Row> {
    let mut data = Tape::default();
    let mut labels = vec![];
    let mut spans = vec![];
    let mut refs = vec![];
    let mut offers = vec![];
    let mut types = TypeRows::default();
    let roots = attrs
        .iter()
        .map(|s| s.computed.as_ref().map(|(ty, _)| types.push(ty)))
        .collect::<Vec<_>>();
    let ids_by_type = types.ids();
    for (s, root) in attrs.iter().zip(roots) {
        let a = &s.attr;
        let (kinds, nodes) = syntax(&a.value);
        let mut ids = vec![0; 2 * kinds.len()];
        let n = k::cl_rows_occurrences(
            a.name.as_bytes(),
            target(a),
            s.computed.is_some(),
            &kinds,
            &mut ids,
        )
        .unwrap();
        assert_ne!(n, u32::MAX, "invalid occurrence projection");
        data.text(&a.name);
        let name = data.finish();
        data.put(s.fonts.is_some() as _);
        if let Some(f) = &s.fonts {
            data.font_attrs(f);
            data.put(f.children as _);
        }
        data.put((s.fonts.is_none() && s.within.is_none()) as _);
        if let Some(around) = &s.within {
            for f in around.iter() {
                data.font_attrs(f);
            }
        }
        let context = data.finish();
        if let Some(root) = root {
            data.put(ids_by_type[root as usize]);
        }
        let ty = data.finish();
        for pair in ids[..n as usize * 2].chunks_exact(2) {
            let v = nodes[pair[0] as usize];
            match (pair[1], v) {
                (0, _) => data.expr(v, 1),
                (_, Expr::Str(s, _)) => {
                    data.put(2);
                    data.text(s);
                }
                (_, Expr::Number(x, _)) => {
                    data.put(3);
                    data.cells.extend([2, x.to_bits()]);
                }
                _ => unreachable!(),
            }
            labels.extend([name, context, ty, pair[1], word(spans.len()), data.finish()]);
            spans.push(v.span());
            let id = word(refs.len());
            let reference = |present| if present { id } else { u32::MAX };
            offers.extend([
                id,
                reference(s.fonts.is_some()),
                reference(s.computed.is_some()),
                reference(s.within.is_some()),
                word(s.element),
                word(s.order),
                word(s.index),
                word(spans.len()),
            ]);
            spans.push(a.span);
            refs.push((s, v));
        }
    }
    let mut ids = vec![0; refs.len()];
    let mut rows = vec![0; 6 * refs.len()];
    let mut places = vec![0; 6 * refs.len()];
    let n = k::cl_rows_capture(
        &data.cells,
        &data.ends,
        &locations(&spans).ids(),
        &labels,
        &offers,
        &mut vec![0; data.ends.len()],
        &mut vec![0; labels.len()],
        &mut ids,
        &mut rows,
        &mut places,
    )
    .unwrap();
    assert_ne!(n, u32::MAX, "invalid row capture");
    rows[..n as usize * 6]
        .chunks_exact(6)
        .map(|r| {
            let (s, v) = refs[r[0] as usize];
            let places = places[r[1] as usize * 6..r[5] as usize * 6]
                .chunks_exact(6)
                .map(|p| Place {
                    row: spans[p[0] as usize],
                    at: spans[p[1] as usize],
                    literal: spans[p[2] as usize],
                    element: p[3] as _,
                    order: p[4] as _,
                    index: p[5] as _,
                })
                .collect::<Vec<_>>();
            Row {
                attr: Attr {
                    span: places[0].at,
                    value: v.clone(),
                    ..s.attr.clone()
                },
                places,
                fonts: refs.get(r[2] as usize).and_then(|(s, _)| s.fonts.clone()),
                computed: refs
                    .get(r[3] as usize)
                    .and_then(|(s, _)| s.computed.clone()),
                within: refs.get(r[4] as usize).and_then(|(s, _)| s.within.clone()),
            }
        })
        .collect()
}

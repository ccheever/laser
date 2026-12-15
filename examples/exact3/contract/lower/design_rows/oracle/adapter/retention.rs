use crate::dr_ffi as k;
use contract_types::{Ref, Ty};

fn word(n: usize) -> u32 {
    n.try_into().unwrap()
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
        let style = |name: &str| {
            file.styles
                .iter()
                .rfind(|s| s.name == name)
                .map(|s| s.attrs.as_slice())
        };
        let class = crate::class::rows(attrs, &style, &[]).ok()?;
        let attrs = class
            .into_iter()
            .flat_map(|(_, rows)| rows)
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
    let count = k::cl_rows_program(&kinds, &mut code).unwrap();
    let mut scopes = vec![typing.clone()];
    let mut types: Vec<Ty> = vec![];
    for pair in code[..count as usize * 2].chunks_exact(2) {
        let t = scopes.last()?;
        let e = nodes[pair[1] as usize];
        match (pair[0], e) {
            (10, _) => {
                let mut refs = vec![];
                e.walk().for_each(|n| {
                    if let Expr::Ident(id, _) = n {
                        refs.push(t.scope.lookup(id).map_or(255, |(r, _)| reference(r)));
                    }
                });
                if k::cl_rows_typed(&syntax(e).0, &refs).unwrap() == 0 {
                    return None;
                }
            }
            (2 | 7, _) => types.push(Ty::String),
            (3, _) => types.push(Ty::Number),
            (4, _) => {
                let b = types.pop()?;
                let a = types.pop()?;
                types.push(a.unify(&b).unwrap_or(Ty::Unknown));
            }
            (6, Expr::Let { name, .. }) => {
                let bound = types.pop()?;
                scopes.push(t.pushed(|s| s.push_let(name, 0, bound)))
            }
            (11, _) => {
                scopes.pop()?;
            }
            (8, Expr::Ident(n, _)) => types.push(t.scope.lookup(n)?.1.clone()),
            (9, Expr::Member(_, f, _)) => {
                let obj = types.pop()?;
                types.push(t.shapes.member(&obj, f)?.1.clone());
            }
            _ => unreachable!(),
        }
    }
    types.pop()
}

fn intern<T: PartialEq>(pool: &mut Vec<T>, v: T) -> u32 {
    if let Some(i) = pool.iter().position(|old| *old == v) {
        return word(i);
    }
    let i = word(pool.len());
    pool.push(v);
    i
}

pub(crate) fn grouped(attrs: Vec<Said>) -> Vec<Row> {
    let mut names = vec![];
    let mut contexts = vec![];
    let mut types = vec![];
    let mut spans = vec![];
    let mut values = vec![];
    let mut literals = vec![];
    let mut keys = vec![];
    let mut refs = vec![];
    let mut offers = vec![];
    for s in &attrs {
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
        let own = s.fonts.as_ref().map(|f| (&f.attrs, f.children));
        let within = s
            .within
            .iter()
            .flat_map(|w| w.iter().map(|f| &f.attrs))
            .collect::<Vec<_>>();
        let context = intern(
            &mut contexts,
            (own, within, s.fonts.is_none() && s.within.is_none()),
        );
        for pair in ids[..n as usize * 2].chunks_exact(2) {
            let v = nodes[pair[0] as usize];
            let key = match (pair[1], v) {
                (0, _) => intern(&mut values, v),
                (_, Expr::Str(text, _)) => intern(&mut literals, (2, text.clone())),
                (_, Expr::Number(x, _)) => intern(&mut literals, (3, x.to_string())),
                _ => unreachable!(),
            };
            keys.extend([
                intern(&mut names, &a.name),
                context,
                intern(&mut types, s.computed.as_ref().map(|c| &c.0)),
                pair[1],
                intern(&mut spans, v.span()),
                key,
            ]);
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
                intern(&mut spans, a.span),
            ]);
            refs.push((s, v));
        }
    }
    let mut ids = vec![0; refs.len()];
    let mut rows = vec![0; 6 * refs.len()];
    let mut places = vec![0; 6 * refs.len()];
    let n = k::cl_rows_materialize(&keys, &offers, &mut ids, &mut rows, &mut places).unwrap();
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

// Syntax projections retained for one synchronous call. Unsupported
// computations keep their operands in source order as an opaque list.
use contract_syntax::{Attr, BinOp, Expr, Node, Span, TemplatePart};
pub(crate) struct View {
    literals: Vec<u32>,
    pub doc: cl_ffi::Syntax,
    pub rows: Vec<u32>,
    pub spans: std::collections::BTreeMap<u32, Span>,
}
impl View {
    pub fn new() -> Self {
        Self {
            literals: vec![],
            doc: cl_ffi::Syntax::new(),
            rows: vec![],
            spans: Default::default(),
        }
    }
    pub fn span(&mut self, s: Span) -> u32 {
        let id = self
            .doc
            .row(2, 0, &[s.line, s.col, s.end_col, s.source_id, 0]);
        self.spans.insert(id, s);
        id
    }
    fn literal(&mut self, text: &str) -> u32 {
        let id = self.doc.string(text);
        self.literals.push(id);
        id
    }
    pub fn expr(&mut self, e: &Expr) -> u32 {
        let s = self.span(e.span());
        let (tag, fields) = match e {
            Expr::Str(value, _) => (1, vec![self.literal(value), s]),
            Expr::Template(parts, _) => {
                let ids: Vec<_> = parts
                    .iter()
                    .map(|p| {
                        let (tag, part) = match p {
                            TemplatePart::Text(t) => (0, self.literal(t)),
                            TemplatePart::Expr(x) => (1, self.expr(x)),
                        };
                        self.doc.row(59, tag, &[part])
                    })
                    .collect();
                (2, vec![self.doc.list(&ids), s])
            }
            Expr::Binary(op, a, b, _) => (
                13,
                vec![
                    if *op == BinOp::Add { 0 } else { 1 },
                    self.expr(a),
                    self.expr(b),
                    s,
                ],
            ),
            Expr::Ternary(a, b, c, _) => (14, vec![self.expr(a), self.expr(b), self.expr(c), s]),
            Expr::Match {
                subject,
                var,
                some,
                none,
                ..
            } => (
                15,
                vec![
                    self.expr(subject),
                    self.doc.string(var),
                    self.expr(some),
                    self.expr(none),
                    s,
                ],
            ),
            Expr::Let {
                name, value, body, ..
            } => (
                22,
                vec![self.doc.string(name), self.expr(value), self.expr(body), s],
            ),
            Expr::Typed(inner, ..) => {
                let ty = self.doc.row(38, 2, &[1, s]);
                (23, vec![self.expr(inner), ty, s])
            }
            _ => {
                let args: Vec<_> = e.operands().map(|x| self.expr(x)).collect();
                (5, vec![self.doc.list(&args), s])
            }
        };
        self.doc.row(58, tag, &fields)
    }
    pub fn attr(&mut self, a: &Attr) -> u32 {
        let name = self.doc.string(&a.name);
        let value = self.expr(&a.value);
        let span = self.span(a.span);
        self.doc.row(55, 0, &[name, value, span, a.written as u32])
    }
    pub fn project<'a>(
        &mut self,
        views: impl Iterator<Item = &'a [Node]>,
        style: fn(&str) -> bool,
    ) -> u32 {
        let mut components = vec![];
        self.rows.clear();
        for view in views {
            let mut nodes = vec![];
            for node in Node::walk(view) {
                let Node::Element {
                    tag,
                    attrs,
                    span,
                    instance,
                    ..
                } = node
                else {
                    continue;
                };
                let attributes: Vec<_> = attrs.iter().map(|a| self.attr(a)).collect();
                let list = self.doc.list(&attributes);
                let name = self.doc.string(tag);
                let site = self.span(*span);
                let parent = self.doc.row(54, 0, &[name, 0, list, 0, site, *instance]);
                for (i, a) in attrs.iter().enumerate() {
                    self.rows
                        .extend([parent, i.try_into().unwrap(), style(&a.name) as u32]);
                }
                nodes.push(parent);
            }
            let list = self.doc.list(&nodes);
            let group = self.doc.row(141, 0, &[u32::MAX, u32::MAX, u32::MAX, 0]);
            components.push(self.doc.component(1, group, list, 0));
        }
        self.doc.file(&components, u32::MAX, &[], &[])
    }
    pub fn scan(&self, own: bool, checked: &[u32]) -> Vec<(u32, Span, u32)> {
        let d = &self.doc;
        let mut contexts = vec![0; d.rows.len() / 4];
        let mut found = vec![0; 3 * contexts.len()];
        let n = cl_ffi::cl_var_tokens_scan(
            own,
            checked,
            &self.rows,
            &d.rows,
            &d.cells,
            &d.ranges,
            &d.kinds,
            &d.edges,
            &d.text,
            &mut contexts,
            &mut found,
        )
        .unwrap() as usize;
        assert!(n <= contexts.len());
        if own {
            let mut ids = vec![0; n];
            assert!(
                cl_ffi::cl_var_tokens_own(
                    &d.rows,
                    &d.cells,
                    &d.ranges,
                    &d.kinds,
                    &d.edges,
                    &d.text,
                    &found[..3 * n],
                    &mut vec![0; 2 * n],
                    &mut ids
                )
                .unwrap()
            );
            for (hit, id) in found.chunks_exact_mut(3).zip(ids) {
                hit[1] = id;
            }
        }
        found[..3 * n]
            .chunks_exact(3)
            .map(|v| (v[0], self.spans[&v[1]], v[2]))
            .collect()
    }
}

// A batch owns candidate payloads until K has validated both revisions.
// Preserve parent-local ordinals, including refused or unchanged rows.
pub(crate) struct Batch {
    elements: bool,
    view: View,
    parents: Vec<u32>,
    changes: Vec<u32>,
    values: std::collections::BTreeMap<u32, Expr>,
}
impl Batch {
    pub fn elements() -> Self {
        Self {
            elements: true,
            ..Self::new()
        }
    }
    pub fn new() -> Self {
        Self {
            elements: false,
            view: View::new(),
            parents: vec![],
            changes: vec![],
            values: Default::default(),
        }
    }
    pub fn group(
        &mut self,
        attrs: &[Attr],
        mut compute: impl FnMut(&Attr) -> Option<(Expr, bool)>,
    ) {
        let ids: Vec<_> = attrs.iter().map(|a| self.view.attr(a)).collect();
        let items = self.view.doc.list(&ids);
        let parent = self.view.doc.row(54, 0, &[1, 0, items, 0, 0, 0]);
        self.parents.push(parent);
        for (i, a) in attrs.iter().enumerate() {
            let (id, status) = if let Some((candidate, refused)) = compute(a) {
                let status = (candidate != a.value) as u32 | ((refused as u32) << 1);
                let id = self.view.expr(&candidate);
                self.values.insert(id, candidate);
                let replacement = if self.elements {
                    let d = &mut self.view.doc;
                    let start = d.rows[4 * ids[i] as usize + 2] as usize;
                    let name = d.cells[start] as u32;
                    let span = d.cells[start + 2] as u32;
                    d.row(55, 0, &[name, id, span, a.written as u32])
                } else {
                    id
                };
                (replacement, status)
            } else {
                (u32::MAX, 0)
            };
            self.changes
                .extend([parent, i.try_into().unwrap(), id, status]);
        }
    }
    pub fn commit(mut self) -> std::vec::IntoIter<Option<Expr>> {
        let d = &mut self.view.doc;
        let nodes = d.list(&self.parents);
        let params = d.row(141, 0, &[u32::MAX, u32::MAX, u32::MAX, 0]);
        let c = d.component(1, params, nodes, 0);
        d.file(&[c], u32::MAX, &[], &[]);
        let mut bodies = vec![u32::MAX; self.changes.len() / 4];
        if self.elements {
            assert!(
                cl_ffi::cl_var_tokens_elements(
                    &d.rows,
                    &d.cells,
                    &d.ranges,
                    &d.kinds,
                    &d.edges,
                    &d.text,
                    &self.parents,
                    &self.changes,
                    &mut bodies
                )
                .unwrap()
            );
        } else {
            assert_eq!(
                cl_ffi::cl_params_publish(
                    &d.rows,
                    &d.cells,
                    &d.ranges,
                    &d.kinds,
                    &d.edges,
                    &d.text,
                    &self.changes,
                    &mut bodies
                )
                .unwrap(),
                1
            );
        }
        bodies
            .into_iter()
            .map(|id| {
                if id == u32::MAX {
                    None
                } else {
                    Some(self.values.remove(&id).unwrap())
                }
            })
            .collect::<Vec<_>>()
            .into_iter()
    }
}

pub(crate) fn parts(e: &Expr) -> Vec<u32> {
    let mut view = View::new();
    let value = view.expr(e);
    let d = &mut view.doc;
    let arg = d.list(&[value]);
    let element = d.row(54, 0, &[1, arg, 0, 0, 0, 0]);
    let nodes = d.list(&[element]);
    let group = d.row(141, 0, &[u32::MAX, u32::MAX, u32::MAX, 0]);
    let c = d.component(1, group, nodes, 0);
    d.file(&[c], u32::MAX, &[], &[]);
    let mut actions = vec![0; d.rows.len() / 4];
    let n = cl_ffi::cl_params_parts(
        &d.rows,
        &d.cells,
        &d.ranges,
        &d.kinds,
        &d.edges,
        &d.text,
        &mut actions,
    )
    .unwrap() as usize;
    assert!(n > 0 && n <= actions.len());
    actions.truncate(n);
    let mut callbacks = vec![0; n];
    let count = cl_ffi::cl_params_callbacks(
        &d.rows,
        &d.cells,
        &d.ranges,
        &d.kinds,
        &d.edges,
        &d.text,
        &actions,
        &mut callbacks,
    )
    .unwrap() as usize;
    assert_eq!(count, actions.iter().filter(|&&a| a != 3).count());
    let mut parts = callbacks[..count].iter();
    for a in &mut actions {
        if *a != 3 {
            *a = *parts.next().unwrap();
        }
    }
    assert!(parts.next().is_none());
    actions
}
pub(crate) fn motion_rows(attrs: &[Attr]) -> Vec<u32> {
    let mut view = View::new();
    let ids: Vec<_> = attrs.iter().map(|a| view.attr(a)).collect();
    let d = &mut view.doc;
    let list = d.list(&ids);
    let parent = d.row(29, 0, &[1, u32::MAX, 0, list, 0, 0]);
    d.file(&[], u32::MAX, &[], &[parent]);
    let mut selected = vec![0; attrs.len()];
    let n = cl_ffi::cl_motion_rows(
        parent,
        &d.rows,
        &d.cells,
        &d.ranges,
        &d.kinds,
        &d.edges,
        &d.text,
        &mut selected,
    )
    .unwrap() as usize;
    assert!(n <= attrs.len());
    selected.truncate(n);
    selected
}

// Convert the provider's string edits to Rust payloads. Every literal
// consumes its original handle, even in a skipped branch or quoted hole.
fn put_timing(e: &mut Expr, put: &mut impl FnMut(&mut String)) {
    match e {
        Expr::Str(s, _) => put(s),
        Expr::Template(parts, _) => {
            for p in parts {
                match p {
                    TemplatePart::Text(s) => put(s),
                    TemplatePart::Expr(child) => put_timing(child, put),
                }
            }
        }
        _ => {
            for child in e.operands_mut() {
                put_timing(child, put);
            }
        }
    }
}
pub(crate) fn timed(
    a: &mut Attr,
    owner: Option<&str>,
    tokens: &[(String, String)],
) -> Vec<(Span, Vec<String>)> {
    let mut view = View::new();
    let id = view.attr(a);
    let d = &mut view.doc;
    let component = owner.map_or(u32::MAX, |s| d.string(s));
    let attrs = d.list(&[id]);
    let node = d.row(54, 0, &[1, 0, attrs, 0, 0, 0]);
    let nodes = d.list(&[node]);
    let params = d.row(141, 0, &[u32::MAX, u32::MAX, u32::MAX, 0]);
    let c = d.component(1, params, nodes, 0);
    d.file(&[c], u32::MAX, &[], &[]);
    let data = cl_ffi::pairs(tokens.iter().map(|(k, v)| (k.as_str(), v.as_str())));
    let mut edits = vec![0; d.ranges.len()];
    let mut sites = vec![0; d.rows.len()];
    let mut names = vec![0; d.text.len() + d.rows.len() / 4];
    let mut offsets = vec![0; tokens.len() + 1];
    let mut dst = vec![0; 128 + d.text.len() * 2];
    let limit = d
        .text
        .len()
        .saturating_mul(1 + tokens.iter().map(|(_, s)| s.len()).max().unwrap_or(0));
    let n = loop {
        let n = cl_ffi::cl_motion_sites(
            &d.rows,
            &d.cells,
            &d.ranges,
            &d.kinds,
            &d.edges,
            &d.text,
            &data,
            component,
            &mut offsets,
            &mut dst,
            &mut edits,
            &mut names,
            &mut sites,
        )
        .unwrap();
        if n != u32::MAX {
            break n as usize;
        }
        assert!(dst.len() < limit, "invalid timing document");
        dst.resize(limit.min(dst.len() * 2), 0);
    };
    assert!(n <= sites.len() / 4);
    let mut ids = view.literals.into_iter();
    put_timing(&mut a.value, &mut |s| {
        let i = 2 * ids.next().unwrap() as usize;
        if edits[i] != u32::MAX {
            *s = String::from_utf8(dst[edits[i] as usize..edits[i + 1] as usize].to_vec()).unwrap();
        }
    });
    assert!(ids.next().is_none());
    sites[..4 * n]
        .chunks_exact(4)
        .map(|r| {
            assert_eq!(r[2], component);
            assert_eq!(r[1] as u64, d.cells[d.rows[4 * id as usize + 2] as usize]);
            let p = r[3] as usize;
            let words = names[p + 1..p + 1 + names[p] as usize]
                .iter()
                .map(|&key| {
                    let bytes = &data[key as usize..];
                    let len = cl_ffi::FormaInput::word_at(bytes, 0) as usize;
                    String::from_utf8(bytes[8..8 + len].to_vec()).unwrap()
                })
                .collect();
            (view.spans[&r[0]], words)
        })
        .collect()
}

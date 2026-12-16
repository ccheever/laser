// Borrowed view projection in contract-syntax row order. Only element
// attributes, child lists, names and literal payloads are observable.
#[derive(Default)]
struct Document {
    rows: Vec<u32>,
    cells: Vec<u64>,
    ranges: Vec<u32>,
    kinds: Vec<u8>,
    edges: Vec<u32>,
    text: Vec<u8>,
    spans: std::collections::HashMap<u32, Span>,
}

impl Document {
    fn row(&mut self, kind: u32, tag: u32, fields: &[u64]) -> u32 {
        let id = u32::try_from(self.rows.len() / 4).unwrap();
        let start = u32::try_from(self.cells.len()).unwrap();
        self.cells.extend(fields);
        self.rows
            .extend([kind, tag, start, u32::try_from(self.cells.len()).unwrap()]);
        id
    }
    fn range(&mut self, kind: u8, start: usize, end: usize) -> u64 {
        let id = self.kinds.len();
        self.kinds.push(kind);
        self.ranges
            .extend([u32::try_from(start).unwrap(), u32::try_from(end).unwrap()]);
        id as u64
    }
    fn list(&mut self, ids: &[u32]) -> u64 {
        let start = self.edges.len();
        self.edges.extend(ids);
        self.range(1, start, self.edges.len())
    }
    fn string(&mut self, s: &str) -> u64 {
        let start = self.text.len();
        self.text.extend(s.as_bytes());
        self.range(0, start, self.text.len())
    }
    fn span(&mut self, s: Span) -> u64 {
        let id = self.row(
            2,
            0,
            &[
                s.line.into(),
                s.col.into(),
                s.end_col.into(),
                s.source_id.into(),
                0,
            ],
        );
        self.spans.insert(id, s);
        id.into()
    }
    fn attr(&mut self, a: &Attr) -> u32 {
        let name = self.string(&a.name);
        let site = self.span(a.value.span());
        let expr = match &a.value {
            Expr::Str(s, _) => {
                let v = self.string(s);
                self.row(58, 1, &[v, site])
            }
            Expr::Number(n, _) => self.row(58, 0, &[n.to_bits(), site]),
            Expr::Bool(b, _) => self.row(58, 3, &[u64::from(*b), site]),
            _ => self.row(58, 4, &[site]),
        };
        let span = self.span(a.span);
        self.row(55, 0, &[name, expr.into(), span, a.written.into()])
    }
    fn view(&mut self, nodes: &[Node], empty: u64) -> u64 {
        // Encode children before parents. K reads them in authored order.
        let mut stack: Vec<_> = nodes.iter().map(|n| (n, None)).collect();
        let mut ids = Vec::new();
        while let Some((node, children)) = stack.pop() {
            let Some(start) = children else {
                stack.push((node, Some(ids.len())));
                stack.extend(node.child_lists().flatten().map(|n| (n, None)));
                continue;
            };
            let mut child = ids.split_off(start);
            child.reverse();
            let list = self.list(&child);
            let span = self.span(node.span());
            let (name, attrs) = match node {
                Node::Element { tag, attrs, .. } => (tag.as_str(), attrs.as_slice()),
                _ => ("", &[][..]),
            };
            let tag = self.string(name);
            let attrs: Vec<_> = attrs.iter().map(|a| self.attr(a)).collect();
            let keys = self.list(&attrs);
            ids.push(self.row(54, 0, &[tag, empty, keys, list, span, 0]));
        }
        ids.reverse();
        self.list(&ids)
    }
}

fn attr_words(file: &File, hatch: bool) -> Vec<(String, Span)> {
    let mut d = Document::default();
    let none = u64::from(u32::MAX);
    let e = d.list(&[]);

    let params = d.row(141, 0, &[none, none, none, e]);
    let anatomy = d.row(13, 0, &[e, e]);
    let members = d.row(134, 0, &[e, e, e]);
    let mut components = vec![];
    for component in &file.components {
        let tag = d.string(&component.name);
        let view = d.view(&component.view, e);
        let site = d.span(component.span);
        components.push(d.row(
            39,
            0,
            &[
                tag,
                e,
                e,
                e,
                0,
                e,
                e,
                e,
                e,
                e,
                e,
                e,
                e,
                e,
                e,
                e,
                view,
                params.into(),
                anatomy.into(),
                members.into(),
                site,
            ],
        ));
    }
    let list = d.list(&components);
    let names = d.row(17, 0, &[e]);
    let header = d.row(16, 0, &[e, e, e, e, names.into(), none, none]);
    let root = d.row(
        20,
        0,
        &[
            header.into(),
            none,
            e,
            e,
            e,
            e,
            e,
            e,
            e,
            e,
            e,
            e,
            e,
            e,
            e,
            none,
            none,
            e,
            e,
            e,
            e,
            e,
            e,
            e,
            e,
            e,
            list,
            none,
            e,
        ],
    );
    let mut scratch = vec![0; d.text.len()];
    let mut result = vec![0; d.spans.len() * 3];
    let count = crate::cl_ffi::cl_dataset_file_words(
        &d.rows,
        &d.cells,
        &d.ranges,
        &d.kinds,
        &d.edges,
        &d.text,
        root,
        hatch,
        &mut scratch,
        &mut result,
    )
    .unwrap();
    result[..count as usize * 3]
        .chunks_exact(3)
        .map(|r| {
            (
                String::from_utf8(d.text[r[0] as usize..r[1] as usize].to_vec()).unwrap(),
                d.spans[&r[2]],
            )
        })
        .collect()
}

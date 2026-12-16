use crate::{cl_ffi, LowerError};
use contract_syntax::{Attr, Expr, Node, Span, StyleDecl};

fn id(i: usize) -> u32 {
    u32::try_from(i).unwrap()
}

fn push(text: &mut Vec<u8>, s: &str) -> [u32; 2] {
    let start = id(text.len());
    text.extend_from_slice(s.as_bytes());
    [start, id(text.len())]
}

#[derive(Default)]
struct Projection {
    text: String,
    spans: Vec<Span>,
    attrs: Vec<u32>,
    expr: Vec<u32>,
    classes: Vec<u32>,
}

impl Projection {
    // The design_rows adapter supplies its word and leaf conversions here.
    fn attributes(
        &mut self,
        attrs: &[Attr],
        exprs: &mut Vec<u32>,
        details: &mut Vec<u32>,
        coordinates: &mut Vec<u32>,
    ) -> [u32; 2] {
        let lo = id(self.spans.len());
        for a in attrs {
            let span = a.span;
            let name = self.word(&a.name);
            let first = id(self.expr.len() / 3);
            self.leaf(&a.value);
            self.attrs.extend(name);
            self.attrs
                .extend([first, id(self.expr.len() / 3), id(self.spans.len())]);
            self.spans.push(span);
            coordinates.extend([span.source_id, span.line, span.col, span.end_col]);
            let (raw, mut projection, _) = project(&a.value);
            let base = id(self.text.len());
            self.text.push_str(std::str::from_utf8(&raw).unwrap());
            for item in projection.chunks_exact_mut(3) {
                item[1] += base;
                item[2] += base;
            }
            let start = id(exprs.len());
            exprs.extend(projection);
            details.extend([start, id(exprs.len()), span.line, u32::from(a.written)]);
        }
        [lo, id(self.spans.len())]
    }
}

pub(crate) fn undrawn(
    cx: &crate::cx::LowerCx,
    view: &[Node],
    styles: &[StyleDecl],
    out: &mut Vec<LowerError>,
) {
    let mut shipped = Vec::new();
    let mut names = Vec::new();
    let mut ends = Vec::new();
    for target in crate::icons::shipped(cx) {
        shipped.extend(push(&mut names, &target.name));
        for origin in target.from {
            ends.push(push(&mut names, &origin)[1]);
        }
        shipped.push(id(ends.len()));
    }
    let mut targets = vec![0; shipped.len() / 3 * 4];
    let mut text = vec![0; names.len() * 2 + shipped.len() * 8];
    let mut origins = vec![0; names.len() + 64];
    let n = cl_ffi::cl_style_hosts_targets(
        &names,
        &ends,
        &mut shipped,
        &mut origins,
        &mut text,
        &mut targets,
    )
    .unwrap();
    assert_ne!(n, u32::MAX);
    text.truncate(n as usize);
    let mut v = Projection {
        text: String::from_utf8(text).unwrap(),
        ..Default::default()
    };
    let mut exprs = Vec::new();
    let mut details = Vec::new();
    let mut coordinates = Vec::new();
    for style in styles {
        let name = v.word(&style.name);
        let rows = v.attributes(&style.attrs, &mut exprs, &mut details, &mut coordinates);
        v.classes.extend(name);
        v.classes.extend(rows);
    }
    let mut elements = Vec::new();
    let mut lists = Vec::new();
    let mut widths = Vec::new();
    for node in Node::walk(view) {
        if let Node::Element {
            tag,
            attrs,
            children,
            ..
        } = node
        {
            elements.extend(v.word(tag));
            elements.extend(v.attributes(attrs, &mut exprs, &mut details, &mut coordinates));
            widths.push(id(children.len()));
        } else {
            elements.extend([0; 4]);
            widths.extend(node.child_lists().map(|list| id(list.len())));
        }
        lists.push(id(widths.len()));
    }
    let text = v.text.as_bytes();
    let mut nodes = vec![0; lists.len() * 5];
    let mut scopes = vec![0; lists.len()];
    let mut index = vec![0; lists.len() + widths.len() + 1];
    let mut ids = vec![0; v.spans.len() + 16];
    let mut projected = vec![0; ids.len() * 7];
    loop {
        let sizes = cl_ffi::cl_style_hosts_walk(
            id(view.len()),
            &lists,
            &widths,
            text,
            &elements,
            &v.attrs,
            &v.expr,
            &v.classes,
            &details,
            &mut index,
            &mut ids,
            &mut nodes,
            &mut projected,
            &mut scopes,
        )
        .unwrap();
        if sizes != u64::MAX {
            assert_eq!(sizes >> 32, lists.len() as u64);
            projected.truncate(sizes as u32 as usize * 7);
            break;
        }
        // A class can occur in several branches. Retry the private loan.
        let next = ids.len().checked_mul(2).unwrap();
        assert!(next <= u32::MAX as usize / 7);
        ids.resize(next, 0);
        projected.resize(next * 7, 0);
    }
    let mut groups = vec![0; 11 * 256 * 5];
    let mut warnings = vec![0; 3 * 256 * 5];
    let mut dst = vec![0; text.len() * 5 + 65536];
    let n = cl_ffi::cl_style_hosts_undrawn(
        text,
        &targets,
        &nodes,
        &projected,
        &exprs,
        &coordinates,
        &mut scopes,
        &mut groups,
        &mut warnings,
        &mut dst,
    )
    .unwrap();
    assert_ne!(n, u32::MAX);
    for row in warnings[..n as usize * 3].chunks_exact(3) {
        out.push(LowerError {
            id: "style-undrawn",
            span: v.spans[row[0] as usize],
            message: String::from_utf8(dst[row[1] as usize..row[2] as usize].to_vec()).unwrap(),
        });
    }
}

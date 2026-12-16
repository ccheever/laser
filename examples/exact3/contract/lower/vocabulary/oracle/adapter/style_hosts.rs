use crate::{cl_ffi, control_roles::Rows, LowerError};
use contract_syntax::{Expr, Node, Span, StyleDecl};

fn push(text: &mut Vec<u8>, s: &str) -> [u32; 2] {
    let start = u32::try_from(text.len()).unwrap();
    text.extend_from_slice(s.as_bytes());
    [start, u32::try_from(text.len()).unwrap()]
}

pub(crate) fn undrawn(
    cx: &crate::cx::LowerCx,
    view: &[Node],
    styles: &[StyleDecl],
    out: &mut Vec<LowerError>,
) {
    let mut targets = Vec::new();
    let mut text = Vec::new();
    for target in crate::icons::shipped(cx) {
        targets.extend(push(&mut text, &target.name));
        targets.extend(push(&mut text, &target.described()));
    }
    let mut nodes = Vec::new();
    let mut attrs = Vec::new();
    let mut spans = Vec::new();
    let mut coordinates = Vec::new();
    let mut exprs = Vec::new();
    let mut widths = Vec::new();
    for node in Node::walk(view) {
        widths.push(u32::try_from(node.child_lists().map(|v| v.len()).sum::<usize>()).unwrap());
        let first = u32::try_from(attrs.len() / 7).unwrap();
        let tag = if let Node::Element {
            tag, attrs: given, ..
        } = node
        {
            for attr in Rows::of(given, styles).all() {
                let span = spans.len();
                spans.push(attr.span);
                coordinates.extend([
                    attr.span.source_id,
                    attr.span.line,
                    attr.span.col,
                    attr.span.end_col,
                ]);
                let (raw, mut projection, _) = project(&attr.value);
                let base = u32::try_from(text.len()).unwrap();
                text.extend(raw);
                for item in projection.chunks_exact_mut(3) {
                    item[1] += base;
                    item[2] += base;
                }
                let (source, row) = crate::dataset::project_row(std::iter::once(attr));
                let name = std::str::from_utf8(&source[row[0] as usize..row[1] as usize]).unwrap();
                attrs.extend(push(&mut text, name));
                attrs.push(u32::try_from(exprs.len()).unwrap());
                exprs.extend(projection);
                attrs.extend([
                    u32::try_from(exprs.len()).unwrap(),
                    u32::try_from(span).unwrap(),
                    attr.span.line,
                    row[5],
                ]);
            }
            tag.as_str()
        } else {
            ""
        };
        nodes.push(u32::MAX);
        nodes.extend(push(&mut text, tag));
        nodes.extend([first, u32::try_from(attrs.len() / 7).unwrap() - first]);
    }
    assert!(cl_ffi::cl_style_hosts_parents(
        u32::try_from(view.len()).unwrap(),
        &widths,
        &mut nodes
    )
    .unwrap());
    let mut scopes = vec![0; nodes.len() / 5];
    let mut groups = vec![0; 11 * 256 * 5];
    let mut warnings = vec![0; 3 * 256 * 5];
    let mut dst = vec![0; text.len() * 5 + 65536];
    let n = cl_ffi::cl_style_hosts_undrawn(
        &text,
        &targets,
        &nodes,
        &attrs,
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
            span: spans[row[0] as usize],
            message: String::from_utf8(dst[row[1] as usize..row[2] as usize].to_vec()).unwrap(),
        });
    }
}

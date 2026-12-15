use super::{BindingsRow, StyleId, attrs::Stream, tree::tree};
use crate::Lowerer;
use contract_syntax::{Attr, BinOp, Expr, Node, Span};

pub(crate) fn host_transform_recipients(
    lower: &Lowerer<'_>,
    nodes: &[Node],
) -> std::collections::BTreeSet<(Span, u32)> {
    let tree = tree(nodes, Some(lower));
    let mut boxes = vec![0; 7 * tree.keys.len()];
    let mut dst = vec![0; tree.keys.len()];
    let count =
        cl_ffi::cl_tags_host_transform_recipients(&tree.data, &tree.rows, &mut boxes, &mut dst)
            .unwrap();
    super::record("recipients");
    let keys = dst[..count as usize]
        .iter()
        .map(|&i| tree.keys[i as usize])
        .collect::<Vec<_>>();
    assert!(keys.windows(2).all(|p| p[0] < p[1]));
    keys.into_iter().collect()
}

impl Lowerer<'_> {
    fn link_request(
        &self,
        tag: &str,
        parent: Option<&str>,
        attrs: &[Attr],
        children: &[Node],
    ) -> (u32, Option<Expr>) {
        let stream = Stream::attrs(attrs);
        let tree = tree(children, None);
        let choice = cl_ffi::cl_tags_link_colour(
            tag.as_bytes(),
            parent.unwrap_or_default().as_bytes(),
            &stream.data,
            &tree.data,
            &tree.rows,
            self.profile == crate::Profile::Terminal,
        )
        .unwrap();
        super::record("link");
        assert_ne!(choice, u64::MAX);
        if choice == 0 {
            return (0, None);
        }
        let offset = (choice >> 32) as u32;
        let expr = stream
            .offsets
            .binary_search(&offset)
            .ok()
            .map(|i| &attrs[i].value);
        let span = expr.map(Expr::span).unwrap_or_default();
        let word = |s: &str| Expr::Str(s.to_owned(), span);
        let selected = match choice as u32 {
            1 => word(LINK_TEXT),
            2 => {
                let empty = Expr::Binary(
                    BinOp::Eq,
                    Box::new(expr.unwrap().clone()),
                    Box::new(word("")),
                    span,
                );
                Expr::Ternary(
                    Box::new(empty),
                    Box::new(word(LINK_INHERIT)),
                    Box::new(word(LINK_TEXT)),
                    span,
                )
            }
            _ => unreachable!(),
        };
        (choice as u32, Some(selected))
    }

    pub(crate) fn link_colour(
        &self,
        tag: &str,
        parent: Option<&str>,
        attrs: &[Attr],
        children: &[Node],
    ) -> Option<Expr> {
        self.link_request(tag, parent, attrs, children).1
    }

    pub(crate) fn link_color(
        &mut self,
        tag: &str,
        parent: Option<&str>,
        attrs: &[Attr],
        children: &[Node],
        scope: &crate::Scope,
        locals: u16,
        bindings: &mut Vec<BindingsRow>,
    ) {
        let (kind, expr) = self.link_request(tag, parent, attrs, children);
        let request = cl_ffi::cl_tags_link_color(kind, 0).unwrap();
        let code = match request {
            1 => Some(self.fixed(true, LINK_TEXT)),
            2 => self.expr_code(&expr.unwrap(), scope, locals).ok(),
            u32::MAX => return,
            _ => unreachable!(),
        };
        let row = cl_ffi::cl_tags_link_color(kind, if code.is_some() { 1 } else { 2 }).unwrap();
        if row != u32::MAX {
            bindings.push(crate::style_row(
                StyleId::ALL[(row & 65535) as usize],
                code.unwrap(),
                row >> 16 != 0,
            ));
        }
    }
}

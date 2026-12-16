fn stage_rows(
    batch: &mut crate::params::live::Batch,
    list: &[Attr],
    tokens: &[(String, String)],
    mut site: impl FnMut(&Attr, Named),
) -> bool {
    let selected = crate::params::live::motion_rows(list);
    let mut wanted = selected.into_iter().peekable();
    let mut any = false;
    let mut ordinal = 0;
    batch.group(list, |a| {
        let index = ordinal;
        ordinal += 1;
        if wanted.peek() != Some(&index) {
            return None;
        }
        wanted.next();
        let (next, found) = attr(a, tokens)?;
        any = true;
        site(a, found);
        Some((next.value, false))
    });
    assert!(wanted.next().is_none());
    any
}
fn apply_rows(attrs: &mut [Attr], edits: &mut impl Iterator<Item = Option<Expr>>) {
    for a in attrs {
        if let Some(x) = edits.next().unwrap() {
            a.value = x;
        }
    }
}
fn apply_nodes(nodes: &mut [Node], edits: &mut impl Iterator<Item = Option<Expr>>) {
    for node in nodes {
        if let Node::Element { attrs, .. } = node {
            apply_rows(attrs, edits);
        }
        for children in node.child_lists_mut() {
            apply_nodes(children, edits);
        }
    }
}
pub(crate) fn attrs(list: &[Attr], tokens: &[(String, String)]) -> Option<Vec<Attr>> {
    if tokens.is_empty() {
        return None;
    }
    let mut batch = crate::params::live::Batch::new();
    if !stage_rows(&mut batch, list, tokens, |_, _| {}) {
        return None;
    }
    let mut out = list.to_vec();
    let mut edits = batch.commit();
    apply_rows(&mut out, &mut edits);
    assert!(edits.next().is_none());
    Some(out)
}

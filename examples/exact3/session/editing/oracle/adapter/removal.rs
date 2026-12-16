// The syntax provider exposes child slices by mutable loan. Resolve
// the preorder ordinal requested by K, consuming no other attributes.
fn edit_take_attr(nodes: &mut [Node], left: &mut usize, index: usize) -> Option<Attr> {
    for node in nodes {
        *left -= 1;
        if *left == 0 {
            return Some(match node {
                Node::Element { attrs, .. } => attrs.remove(index),
                Node::Use { args, .. } => args.remove(index),
                _ => unreachable!(),
            });
        }
        for children in node.child_lists_mut() {
            if let Some(attr) = edit_take_attr(children, left, index) {
                return Some(attr);
            }
        }
    }
    None
}

fn remove(file: &mut File, head: Span, property: &str) -> Option<(Span, Span)> {
    let rows = EditRemoval::new(file);
    let at = [head.line, head.col, head.end_col, head.source_id];
    let choice = k::ses_edit_remove(
        &rows.nodes,
        &at,
        &rows.attrs,
        &rows.names,
        property.as_bytes(),
    )
    .unwrap();
    assert_ne!(choice, u64::MAX);
    if choice == 0 {
        return None;
    }
    let mut left = (choice >> 32) as usize;
    let index = choice as u32 as usize - 1;
    let removed = file
        .components
        .iter_mut()
        .chain(&mut file.members)
        .find_map(|component| edit_take_attr(&mut component.view, &mut left, index))
        .unwrap();
    file.names.expression(&removed.value)
}

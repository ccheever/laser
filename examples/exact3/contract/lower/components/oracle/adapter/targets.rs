pub(crate) fn has_children_slot(c: &Component) -> bool {
    let kinds: Vec<_> = crate::components::view_projection(c, false)
        .0
        .into_iter()
        .map(node_tag)
        .collect();
    cl_ffi::ffi::cl_components_children(&kinds).unwrap()
}
fn node_tag(n: &Node) -> u32 {
    match n {
        Node::Children { .. } => 1,
        Node::Use { .. } => 2,
        _ => 0,
    }
}
pub(crate) fn direct_use_targets(c: &Component) -> Vec<&str> {
    let view: Vec<_> = crate::components::view_projection(c, false).0;
    let kinds: Vec<_> = view.iter().map(|n| node_tag(n)).collect();
    let mut ids = vec![0; view.len()];
    let count = cl_ffi::ffi::cl_components_targets(&kinds, &mut ids).unwrap();
    ids[..count as usize]
        .iter()
        .map(|&i| match view[i as usize] {
            Node::Use { name, .. } => name.as_str(),
            _ => unreachable!(),
        })
        .collect()
}

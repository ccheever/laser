fn nodes(file: &File) -> impl Iterator<Item = &Node> {
    let (items, members, roots, edges) = edit_node_table(file);
    let mut order = vec![0; items.len()];
    let count = k::ses_edit_walk(
        members,
        roots,
        &edges,
        &mut vec![0; items.len()],
        &mut order,
    )
    .unwrap();
    order.truncate(count.try_into().unwrap());
    order.into_iter().map(move |index| items[index as usize])
}

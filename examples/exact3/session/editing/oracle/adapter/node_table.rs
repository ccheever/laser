// Expose the syntax provider in breadth-first order. The optional
// members view occupies the first positions in the loan.
fn edit_node_table(file: &File) -> (Vec<&Node>, u32, u32, Vec<u32>) {
    let mut items = Vec::new();
    if let Some(component) = &file.members {
        items.extend(&component.view);
    }
    let members = items.len().try_into().unwrap();
    for component in &file.components {
        items.extend(&component.view);
    }
    let roots = items.len().try_into().unwrap();
    let mut edges = Vec::new();
    let mut i = 0;
    while i < items.len() {
        let node: &Node = items[i];
        let first = items.len();
        for list in node.child_lists() {
            items.extend(list);
        }
        edges.extend([
            u32::try_from(first).unwrap(),
            (items.len() - first).try_into().unwrap(),
        ]);
        i += 1;
    }
    (items, members, roots, edges)
}

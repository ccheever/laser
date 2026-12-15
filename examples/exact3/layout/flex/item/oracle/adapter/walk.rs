fn walk(
    width: bool,
    tree: &dyn LayoutTree,
    arena: &FragmentArena,
    node: NodeKey,
    s: &BoxStyle,
) -> bool {
    let mut state = [0; 70];
    let mut visits = [node; 65];
    let mut row = tree_words(tree, arena, node, s);
    loop {
        let answer = flex_k::fx_natural_step(width, &row, &mut state).unwrap();
        for &entry in &state[57..57 + state[3] as usize] {
            arena.set_natural_flag(
                visits[(entry >> 8) as usize],
                tree.natural_gen().unwrap(),
                (entry as u8) >> 2,
                entry & 3 == 2,
            );
        }
        if answer != 0 {
            return answer == 2;
        }
        let parent = state[0] as usize - 1;
        let child = tree.children(visits[state[43 + parent] as usize])[state[4 + parent] as usize];
        visits[state[2] as usize + 1] = child;
        row = tree_words(tree, arena, child, tree.style(child));
    }
}

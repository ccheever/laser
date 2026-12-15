fn place_items(
    tree: &dyn LayoutTree,
    kids: &[NodeKey],
    ncols: usize,
    dense: bool,
    dirty: &[usize],
) -> Option<(Vec<ItemCell>, usize, [Option<usize>; MAX_SIMPLE_COLS])> {
    let input = patch_input(tree, kids, ncols, dense, dirty);
    let mut reply = alloc::vec![0;34+4*kids.len()];
    if gd_native::patch::ffi::gd_patch_place(&input, &mut reply).unwrap() == 0 {
        return None;
    }
    let cells = reply[34..]
        .chunks_exact(4)
        .map(|r| ItemCell {
            row_start: r[0] as usize,
            row_end: r[1] as usize,
            col_start: r[2] as usize,
            col_end: r[3] as usize,
        })
        .collect();
    Some((
        cells,
        reply[1] as usize,
        core::array::from_fn(|i| (reply[i + 2] as usize).checked_sub(1)),
    ))
}

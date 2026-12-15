// Observe the original private program after the original selector runs.
pub(super) fn program_words(p: &Plan, column: StyleColumn, links: RegionLinks) -> Vec<u32> {
    let (_, erased) = select(p, column, links, Box::new(0u32));
    let Some(cells) = erased.downcast_ref::<Cells>() else {
        return vec![0];
    };
    let mut dst = vec![
        1,
        cells.links.kept.is_some() as u32,
        crate::vocab::list_row_inset(column).map_or(u32::MAX, f32::to_bits),
        p.nodes.len() as u32,
    ];
    dst.resize(4 + p.nodes.len(), 0);
    for (&id, fields) in &cells.fields {
        for (prop, _) in fields {
            dst[4 + id as usize] |= match *prop {
                P::SHRINK => 1,
                P::PAD_LEFT => 2,
                P::PAD_RIGHT => 4,
                P::BOX_SIZING => 8,
                _ => unreachable!(),
            };
        }
    }
    dst
}

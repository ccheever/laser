pub(crate) fn observed(c: char) -> u32 {
    let mut bits = 0;
    for (i, bit) in [
        is_western_typography_punct(c),
        is_coalescable_script_char(c),
        is_safe_ltr_space_edge_neighbor(c),
        is_cjk_punct_outside(c),
        is_cjk_compressible_edge(c),
        is_safe_fallback_neighbor(c, false),
        is_safe_fallback_neighbor(c, true),
    ]
    .into_iter()
    .enumerate()
    {
        bits |= (bit as u32) << i;
    }
    bits | coalesce_script_core(c).map_or(0, |s| (s as u32 + 1) << 8)
}

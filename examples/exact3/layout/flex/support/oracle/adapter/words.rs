fn s_unit(v: u32) -> U {
    U::from_raw(v as i32)
}
fn s_length(v: LengthValue, b: Option<U>, s: BoxSizing, e: U, c: &CalcTable) -> Vec<u32> {
    let mut d = len_words(v).to_vec();
    d.extend([
        b.is_some() as u32,
        raw(b),
        s as u32,
        e.raw() as u32,
        c.fx_entries().1 as u32,
    ]);
    d.extend(calc_words(c));
    d
}
fn s_lengths(v: &[LengthValue; 4]) -> Vec<u32> {
    v.iter().flat_map(|&x| len_words(x)).collect()
}
fn s_ratio(r: AspectRatio, s: &BoxStyle, edges: [U; 2], to: usize, from: U) -> [u32; 8] {
    let [w, h] = r.fx_words();
    [
        w,
        h,
        s.box_sizing as u32,
        s.aspect_ratio_content_box as u32,
        edges[0].raw() as u32,
        edges[1].raw() as u32,
        to as u32,
        from.raw() as u32,
    ]
}

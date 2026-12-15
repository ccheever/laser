fn loan_row(words: &[u32]) -> [u32; 18] {
    let mut d = [0; 18];
    d[..words.len()].copy_from_slice(words);
    d
}
fn loan_input(old: Option<FragmentId>, new: u32) -> [u32; 18] {
    loan_row(&[old.is_some() as u32, old.unwrap_or_default().0, new])
}
fn loan_lines(s: &SmallLines) -> [u32; 18] {
    match s {
        SmallLines::One(_) => loan_row(&[1, 1]),
        SmallLines::Many(v) => loan_row(&[v.len() as u32, v.capacity() as u32]),
    }
}
fn loan_fragment(size: [U; 2], r: LayoutRect, b: Baselines, p: HeightProof, n: u32) -> [u32; 18] {
    loan_row(&[
        size[0].raw() as u32,
        size[1].raw() as u32,
        r.x.raw() as u32,
        r.y.raw() as u32,
        r.width.raw() as u32,
        r.height.raw() as u32,
        raw(b.first),
        raw(b.last),
        bits([b.first.is_some(), b.last.is_some()]),
        p as u32,
        0,
        n,
    ])
}
fn loan_info(arena: &FragmentArena, id: FragmentId, s: &BoxStyle) -> [u32; 18] {
    let mut d = arena.with(id, |f| {
        loan_fragment(
            [f.size.width, f.size.height],
            f.overflow,
            f.baselines,
            f.proof,
            f.out_of_flow.len() as u32,
        )
    });
    d[12..15].copy_from_slice(&[
        s.writing.mode as u32,
        s.overflow[0] as u32,
        s.overflow[1] as u32,
    ]);
    d
}
fn loan_space(
    basis: [Option<U>; 2],
    inner: [Option<U>; 2],
    def: [bool; 2],
    a: usize,
    b: usize,
    it: &SimpleItem,
    main: U,
    cross: Option<U>,
) -> [u32; 18] {
    let [t, r, v, l] = it.margin.map(|x| x.raw() as u32);
    [
        a as u32,
        b as u32,
        raw(basis[0]),
        raw(basis[1]),
        bits(basis.map(|x| x.is_some())),
        main.raw() as u32,
        bits(def),
        it.flags as u32,
        cross.is_some() as u32,
        raw(cross),
        it.cross_known.0 as u32,
        bits(inner.map(|x| x.is_some())),
        raw(inner[0]),
        raw(inner[1]),
        t,
        r,
        v,
        l,
    ]
}

pub(crate) fn pens(runs: &[Run<'_>]) -> Vec<Vec<(f64, f64)>> {
    let mut start = None;
    runs.iter()
        .map(|r| {
            let (g, next, _) = pen_row(r.width, start, r.rtl, &r.positions, &r.advances);
            start = Some(next);
            g
        })
        .collect()
}

fn pen_row(
    width: f64,
    start: Option<f64>,
    rtl: bool,
    x: &[CGPoint],
    w: &[CGSize],
) -> (Vec<(f64, f64)>, f64, bool) {
    let data: Vec<_> = x
        .iter()
        .zip(w)
        .flat_map(|(p, d)| [p.x.to_bits(), d.width.to_bits()])
        .collect();
    let mut output = vec![0; data.len() + 2];
    assert!(k::ct_pens(
        width,
        start.unwrap_or_default(),
        start.is_none(),
        rtl,
        &data,
        &mut output
    )
    .unwrap());
    let g = output[..data.len()]
        .chunks_exact(2)
        .map(|p| (f64::from_bits(p[0]), f64::from_bits(p[1])))
        .collect();
    (
        g,
        f64::from_bits(output[data.len()]),
        output[data.len() + 1] != 0,
    )
}
pub(crate) fn monotone<T>(glyphs: &mut [T], rtl: bool, cluster: impl Fn(&mut T) -> &mut u32) {
    let mut c: Vec<_> = glyphs.iter_mut().map(|g| *cluster(g)).collect();
    k::ct_monotone(&mut c, rtl).unwrap();
    for (g, x) in glyphs.iter_mut().zip(c) {
        *cluster(g) = x;
    }
}

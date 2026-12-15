fn same(x: f32) -> u32 {
    k::p3_pack_same(x).unwrap()
}
fn vector(v: V) -> [u32; 3] {
    [v.x, v.y, v.z].map(same)
}
fn reach(r: &Row, rp: &RowPoints) -> [f32; 2] {
    let v = k::p3_pack_reach(&r.input(rp, None), r.count as _).unwrap();
    [v.x, v.y]
}
fn bits(
    r: &Row,
    rp: &RowPoints,
    (support, masses, reach): ([f32; 4], [f32; 2], [f32; 2]),
    th: f32,
) -> Vec<u32> {
    let mut row = r.header();
    row.ends = k::P3PartPair {
        i: r.ids[0] as _,
        j: r.ids[1] as _,
    };
    let mut w = r.input(rp, None);
    [w.a.mass, w.b.mass] = masses;
    let mut data = vec![0; 199];
    let len = k::p3_pack_bits(&row, &w, pair(reach), &support, th, &mut data).unwrap();
    data.truncate(len as _);
    data
}

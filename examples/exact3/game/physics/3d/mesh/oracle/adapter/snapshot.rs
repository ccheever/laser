fn mesh_snapshot(p: kg::P3Patch, a: &Part, b: &Part) -> Patch {
    let row = kg::p3_mesh_snapshot(&p, a.1.try_into().unwrap(), b.1.try_into().unwrap()).unwrap();
    assert!(row.count <= 4);
    Patch {
        n: V::new(row.nx, row.ny, row.nz),
        count: row.count as usize,
        degraded: row.degraded != 0,
        lower_bound: (row.has_lower != 0).then_some(row.lower),
        points: [row.p0, row.p1, row.p2, row.p3].map(|w| Witness {
            a: V::new(w.ax, w.ay, w.az),
            b: V::new(w.bx, w.by, w.bz),
            feature: [w.i, w.j],
        }),
    }
}

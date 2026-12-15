use g3_native as k;

fn height_error(code: u32, count: u64) -> String {
    match code {
        1 => "heightfield requires finite min < max and seg_x, seg_z >= 1".into(),
        2 => "heightfield min_span requires a finite non-negative value".into(),
        3 => "heightfield vertex or index count overflow".into(),
        4 => format!("heightfield vertex count {count} exceeds cap {MAX_HEIGHTFIELD_VERTICES}"),
        5 => "heightfield step size requires a finite non-zero extent".into(),
        6 => "heightfield buffer allocation failed".into(),
        7 => "heightfield sampled a non-finite height".into(),
        8 => "a heightfield's columns must have between 1 and 256 segments".into(),
        9 => "a heightfield's rows must have between 1 and 256 segments".into(),
        10 => {
            "a heightfield's extents: one is not positive and finite; give positive, finite sizes"
                .into()
        }
        _ => unreachable!(),
    }
}
fn loan(n: usize) -> Result<Vec<u32>, String> {
    let mut out = Vec::new();
    out.try_reserve_exact(n).map_err(|_| height_error(6, 0))?;
    out.resize(n, 0);
    Ok(out)
}
fn sample_heights(
    mut s: [u32; 10],
    mut height: impl FnMut(f32, f32) -> f32,
) -> Result<Shape, String> {
    let mut h = loan(s[7] as usize)?;
    let mut v = loan(s[7] as usize * 7)?;
    let mut ix = loan(s[8] as usize)?;
    loop {
        let q = k::g3_shape_height_next(&s).unwrap();
        match q.op {
            1 => {
                let y = height(f32::from_bits(q.target), f32::from_bits(q.generation));
                let status =
                    k::g3_shape_height_accept(q.first, y.to_bits(), &mut s, &mut h).unwrap();
                if status != 0 {
                    return Err(height_error(status, 0));
                }
            }
            2 => break,
            _ => unreachable!(),
        }
    }
    let r = k::g3_shape_height_finish(&s, &h, &mut v, &mut ix).unwrap();
    assert_eq!((r.vertex_count, r.index_count), (s[7], s[8]));
    Ok(crate::shapes::publish(&v, ix, r))
}
impl Shape {
    pub fn try_heightfield_bounds(
        a: [f32; 2],
        b: [f32; 2],
        nx: u32,
        nz: u32,
        min_span: f32,
        height: impl FnMut(f32, f32) -> f32,
    ) -> Result<Shape, String> {
        let mut s = [0; 10];
        let [x0, z0] = a.map(f32::to_bits);
        let [x1, z1] = b.map(f32::to_bits);
        let status = k::g3_shape_try_heightfield_bounds(
            x0,
            z0,
            x1,
            z1,
            nx,
            nz,
            min_span.to_bits(),
            usize::BITS == 32,
            &mut s,
        )
        .unwrap();
        if status.tag != 0 {
            return Err(height_error(status.tag, status.requested));
        }
        sample_heights(s, height)
    }
    pub fn heightfield(
        cols: u32,
        rows: u32,
        size_x: f32,
        size_z: f32,
        height: impl Fn(f32, f32) -> f32,
    ) -> Shape {
        let mut s = [0; 10];
        let status =
            k::g3_shape_heightfield(cols, rows, size_x.to_bits(), size_z.to_bits(), &mut s)
                .unwrap();
        if status.tag != 0 {
            panic!("{}", height_error(status.tag, status.requested));
        }
        sample_heights(s, height).unwrap_or_else(|message| panic!("{}", message))
    }
}

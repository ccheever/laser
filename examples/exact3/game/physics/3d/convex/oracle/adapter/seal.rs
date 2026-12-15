use group_bridge as k;

pub(super) fn kv(v: V) -> k::GMV3 {
    k::GMV3 {
        x: v.x,
        y: v.y,
        z: v.z,
    }
}
pub(super) fn rv(v: k::GMV3) -> V {
    V::new(v.x, v.y, v.z)
}
pub(super) fn frame(g: &Geometry) -> k::P3ConvexFrame {
    let (tag, radius, half) = match g.kind {
        Kind::Round { radius, half } => (1, radius, V::new(0., half, 0.)),
        Kind::Box(h) => (2, 0., h),
        Kind::Hull(_) => (3, 0., V::ZERO),
        _ => unreachable!(),
    };
    let [x, y, z] = g.axes.map(kv);
    k::P3ConvexFrame {
        tag,
        radius,
        half: kv(half),
        centre: kv(g.centre),
        x,
        y,
        z,
    }
}
pub(super) fn store(g: &Geometry) -> &[u32] {
    match &g.kind {
        Kind::Hull(h) => &h.store,
        _ => &[],
    }
}
pub(super) fn patch(p: k::P3Patch) -> Patch {
    Patch {
        n: rv(p.n),
        count: p.count as usize,
        degraded: p.degraded,
        lower_bound: p.has_lower.then_some(p.lower),
        points: [p.p0, p.p1, p.p2, p.p3].map(|w| Witness {
            a: rv(w.a),
            b: rv(w.b),
            feature: [w.i, w.j],
        }),
    }
}
fn input(vertices: &[V], faces: &[Vec<u32>]) -> Vec<u32> {
    let mut data = vec![
        vertices.len().try_into().unwrap(),
        faces.len().try_into().unwrap(),
        0,
    ];
    for p in vertices {
        data.extend([p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]);
    }
    let mut pos = 0u32;
    data.push(pos);
    for f in faces {
        pos = pos.checked_add(f.len().try_into().unwrap()).unwrap();
        data.push(pos);
    }
    data[2] = pos;
    data.extend(faces.iter().flatten());
    data
}
impl ConvexHull3D {
    pub fn seal(vertices: Vec<V>, faces: Vec<Vec<u32>>) -> Result<Self, StepError> {
        let src = input(&vertices, &faces);
        let [n, f, c] = [src[0], src[1], src[2]];
        let mut store = vec![0; k::p3_hull_words(n, f, c).unwrap() as usize];
        let mut tmp = vec![0; k::p3_hull_scratch(c).unwrap() as usize];
        match k::p3_hull_seal(&src, &mut store, &mut tmp).unwrap() {
            0 => {}
            1 => return Err(StepError::Invalid("closed hull")),
            2 => return Err(StepError::Invalid("nonfinite scalar")),
            3 => return Err(StepError::Invalid("hull indices")),
            4 => return Err(StepError::Invalid("convex hull plane")),
            5 => return Err(StepError::Invalid("convex face winding")),
            6 => return Err(StepError::Invalid("hull edge incidence")),
            status => panic!("hull workspace {status}"),
        }
        let v = |x: &[u32]| {
            V::new(
                f32::from_bits(x[0]),
                f32::from_bits(x[1]),
                f32::from_bits(x[2]),
            )
        };
        let lo = v(&store[4..]);
        let hi = v(&store[7..]);
        let inner_radius = f32::from_bits(store[10]);
        let at = 8 + src.len();
        let end = at + 3 * faces.len();
        let normals = store[at..end].chunks_exact(3).map(v).collect();
        let edges = store[end..]
            .chunks_exact(4)
            .map(|x| x.try_into().unwrap())
            .collect();
        Ok(Self {
            vertices,
            faces,
            normals,
            edges,
            lo,
            hi,
            inner_radius,
            store,
        })
    }
}

// The original open terrain facet is not a closed hull. Project its
// existing arrays once, when the terrain adapter creates the facet.
fn facet_store(
    v: &[V],
    faces: &[Vec<u32>],
    normals: &[V],
    edges: &[[u32; 4]],
    lo: V,
    hi: V,
) -> Vec<u32> {
    let src = input(v, faces);
    let mut s = src[..3].to_vec();
    s.push(edges.len() as u32);
    for p in [lo, hi] {
        s.extend([p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]);
    }
    s.push(f32::INFINITY.to_bits());
    s.extend(&src[3..]);
    for p in normals {
        s.extend([p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]);
    }
    s.extend(edges.iter().flatten());
    s
}

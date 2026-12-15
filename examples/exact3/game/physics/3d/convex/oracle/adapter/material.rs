impl Geometry {
    pub(crate) fn source_material(
        m: exact_game_physics_sources::MaterialShape,
    ) -> Result<Self, StepError> {
        use exact_game_physics_sources::MaterialShape;
        let z = V::ZERO;
        let (tag, [a, b, c]) = match m {
            MaterialShape::Box(w) => (0, [w.min, w.max, z]),
            MaterialShape::Line(_) => (1, [z; 3]),
            MaterialShape::Facet(points) => (2, points.map(vec3)),
        };
        let mut store = vec![0; 65];
        let result = k::p3_source_material(tag, kv(a), kv(b), kv(c), &mut store).unwrap();
        match result.status {
            0 => {}
            1 => return Err(StepError::Invalid("planar terrain in spatial material")),
            2 => return Err(StepError::Invalid("nonfinite scalar")),
            3 => return Err(StepError::Invalid("box extents")),
            4 => return Err(StepError::Invalid("triangle area")),
            status => panic!("source projection {status}"),
        }
        let f = result.frame;
        let kind = match f.tag {
            2 => Kind::Box(rv(f.half)),
            3 => {
                let v = |x: &[u32]| {
                    V::new(
                        f32::from_bits(x[0]),
                        f32::from_bits(x[1]),
                        f32::from_bits(x[2]),
                    )
                };
                let vertices = store[11..20].chunks_exact(3).map(v).collect();
                let faces = store[20..26]
                    .windows(2)
                    .map(|s| store[26 + s[0] as usize..26 + s[1] as usize].to_vec())
                    .collect();
                let normals = store[38..53].chunks_exact(3).map(v).collect();
                let edges = store[53..65]
                    .chunks_exact(4)
                    .map(|e| e.try_into().unwrap())
                    .collect();
                Kind::Hull(Shared::new(ConvexHull3D {
                    vertices,
                    faces,
                    normals,
                    edges,
                    lo: v(&store[4..]),
                    hi: v(&store[7..]),
                    inner_radius: f32::from_bits(store[10]),
                    store,
                }))
            }
            _ => unreachable!(),
        };
        Ok(Self {
            kind,
            axes: [f.x, f.y, f.z].map(rv),
            centre: rv(f.centre),
        })
    }
}

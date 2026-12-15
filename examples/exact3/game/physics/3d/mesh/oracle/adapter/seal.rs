use mesh_bridge as k;

impl TriMesh3D {
    pub fn seal(vertices: Vec<V>, triangles: Vec<[u32; 3]>) -> Result<Self, StepError> {
        let n = u32::try_from(vertices.len()).map_err(|_| StepError::Overflow("mesh vertices"))?;
        let t =
            u32::try_from(triangles.len()).map_err(|_| StepError::Overflow("mesh triangles"))?;
        let mut src = vec![n, t];
        for p in &vertices {
            src.extend([p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]);
        }
        src.extend(triangles.iter().flatten());
        let mut store = vec![0; k::p3_mesh_words(n, t).unwrap() as usize];
        let mut tmp = vec![0; k::p3_mesh_scratch(t).unwrap() as usize];
        match k::p3_mesh_seal(&src, &mut store, &mut tmp).unwrap() {
            0 => {}
            1 => return Err(StepError::Invalid("empty triangle mesh")),
            2 => return Err(StepError::Invalid("nonfinite scalar")),
            3 => return Err(StepError::Invalid("triangle index")),
            4 => return Err(StepError::Invalid("triangle area")),
            5 => return Err(StepError::Invalid("nonmanifold mesh edge")),
            6 => return Err(StepError::Invalid("mesh winding")),
            status => panic!("bad mesh loan {status}"),
        }
        drop(tmp);
        drop(src);
        // The unported query and contact bodies need the original Rust
        // layout. Each field below is a projection of a sealed K table.
        let mut words = store.as_slice();
        let mut take = |len: usize| words.split_off(..len).unwrap();
        let vec3 = |x: &[u32]| {
            V::new(
                f32::from_bits(x[0]),
                f32::from_bits(x[1]),
                f32::from_bits(x[2]),
            )
        };
        let header = take(11);
        let count = header[2] as usize;
        let nodes = header[3] as usize;
        let t = t as usize;
        let n = n as usize;
        take(3 * n + 3 * t);
        let normals = take(3 * t).chunks_exact(3).map(vec3).collect();
        let neighbors = take(3 * t)
            .chunks_exact(3)
            .map(|r| r.try_into().unwrap())
            .collect();
        let offsets = take(n + 1);
        let incident_rows = take(3 * t);
        let incident = offsets
            .windows(2)
            .map(|r| incident_rows[r[0] as usize..r[1] as usize].to_vec())
            .collect();
        let clusters = take(t)[..count].to_vec();
        let representatives = take(t)[..count].to_vec();
        let interior = take(t).iter().map(|&x| x as u8).collect();
        let spans = take(2 * t)[..2 * count]
            .chunks_exact(2)
            .map(|r| [f32::from_bits(r[0]), f32::from_bits(r[1])])
            .collect();
        let nodes = take(8 * nodes)
            .chunks_exact(8)
            .map(|r| Node {
                lo: vec3(r),
                hi: vec3(&r[3..]),
                end: r[6],
                triangle: r[7],
            })
            .collect();
        Ok(Self {
            vertices,
            triangles,
            normals,
            neighbors,
            incident,
            clusters,
            representatives,
            interior,
            spans,
            plane_eps: f32::from_bits(header[4]),
            nodes,
            lo: vec3(&header[5..]),
            hi: vec3(&header[8..]),
        })
    }
}

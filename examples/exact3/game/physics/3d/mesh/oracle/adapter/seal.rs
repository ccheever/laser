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
        Ok(Self::project(store))
    }
    fn project(store: Vec<u32>) -> Self {
        let [n,t] = [store[0],store[1]];
        // Project typed views for the public API and compatibility tests.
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
        let vertices = take(3 * n).chunks_exact(3).map(vec3).collect();
        let triangles = take(3 * t).chunks_exact(3)
            .map(|r| r.try_into().unwrap()).collect();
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
        Self {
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
            store,
        }
    }
}

// The Rust trait lends its remaining bytes. The K decoder returns both the
// cursor and the error position relative to the loan, including on failure.
impl Data for TriMesh3D {
    fn shape() -> exact_game_data::Shape {
        use exact_game_data::{Reader, Shape};
        let mut buf = [0; 128];
        let size = k::p3_mesh_shape_bytes(&mut buf).unwrap() as usize;
        let mut shape = Shape::decode(&mut Reader::new(&buf[..size])).unwrap();
        // Names exist on the in-memory descriptors only.
        let Shape::Record(root) = &mut shape else { unreachable!() };
        root.name = "exact.physics.tri_mesh_3d";
        root.fields[0].name = "vertices";
        root.fields[1].name = "triangles";
        let Shape::Seq(v, _) = &mut root.fields[0].shape else { unreachable!() };
        let Shape::Record(vector) = v.as_mut() else { unreachable!() };
        vector.name = "Vec3";
        for (field, name) in vector.fields.iter_mut().zip(["x", "y", "z"]) {
            field.name = name;
        }
        shape
    }
    fn encode(&self, w: &mut exact_game_data::Writer) {
        let mut buf = vec![0; 8 + 12 * (self.vertices.len() + self.triangles.len())];
        let end = k::p3_mesh_encode(&self.store, &mut buf, 0).unwrap() as usize;
        w.raw(&buf[..end]);
    }
    fn decode(r: &mut exact_game_data::Reader) -> Result<Self, exact_game_data::DecodeError> {
        use exact_game_data::DecodeError;
        let base = r.position();
        let mut size = 64usize;
        let (mut store, result) = loop {
            let capacity = size.saturating_mul(4).min(u32::MAX as usize);
            let mut store = vec![0; capacity];
            let result = k::p3_mesh_decode(
                r.rest(), 0, &mut vec![0; size], &mut store, &mut vec![0; capacity],
            ).unwrap();
            if result.code != 8 {
                break (store, result);
            }
            assert!(size < u32::MAX as usize, "mesh exceeds a K slice");
            size = size.saturating_mul(2).min(u32::MAX as usize);
        };
        r.take(result.pos as usize)?;
        let at = base + result.at as usize;
        match (result.code, result.why) {
            (0, _) => {}
            (1, _) => return Err(DecodeError::End { at }),
            (2, 3) => return Err(DecodeError::Invalid { at, what: "a count within the bytes" }),
            (2, 0x5033) => return Err(DecodeError::Invalid { at, what: "invalid sealed topology" }),
            status => panic!("mesh reader {status:?}"),
        }
        store.truncate(k::p3_mesh_words(store[0], store[1]).unwrap() as usize);
        Ok(Self::project(store))
    }
}

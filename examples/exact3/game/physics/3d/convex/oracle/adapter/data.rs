// The Rust trait lends its remaining bytes. The K decoder returns both the
// cursor and the error position relative to the loan, including on failure.
impl Data for ConvexHull3D {
    fn shape() -> exact_game_data::Shape {
        use exact_game_data::{Reader, Shape};
        let mut buf = [0; 128];
        let size = k::p3_hull_shape_bytes(&mut buf).unwrap() as usize;
        let mut shape = Shape::decode(&mut Reader::new(&buf[..size])).unwrap();
        // Names exist on the in-memory descriptors only.
        let Shape::Record(root) = &mut shape else { unreachable!() };
        root.name = "exact.physics.convex_hull_3d";
        root.fields[0].name = "vertices";
        root.fields[1].name = "faces";
        let Shape::Seq(v, _) = &mut root.fields[0].shape else { unreachable!() };
        let Shape::Record(vector) = v.as_mut() else { unreachable!() };
        vector.name = "Vec3";
        for (field, name) in vector.fields.iter_mut().zip(["x", "y", "z"]) {
            field.name = name;
        }
        shape
    }
    fn encode(&self, w: &mut exact_game_data::Writer) {
        let mut buf = vec![0; self.store.len() * 4];
        let end = k::p3_hull_encode(&self.store, &mut buf, 0).unwrap() as usize;
        w.raw(&buf[..end]);
    }
    fn decode(r: &mut exact_game_data::Reader) -> Result<Self, exact_game_data::DecodeError> {
        use exact_game_data::DecodeError;
        let base = r.position();
        let mut size = 64usize;
        let (mut store, result) = loop {
            let mut store = vec![0; 4 * size];
            let result = k::p3_hull_decode(
                r.rest(), 0, &mut vec![0; size], &mut store, &mut vec![0; 4 * size],
            ).unwrap();
            if result.code != 8 {
                break (store, result);
            }
            size *= 2;
        };
        r.take(result.pos as usize)?;
        let at = base + result.at as usize;
        match (result.code, result.why) {
            (0, _) => {}
            (1, _) => return Err(DecodeError::End { at }),
            (2, 3) => return Err(DecodeError::Invalid { at, what: "a count within the bytes" }),
            (2, 0x5033) => return Err(DecodeError::Invalid { at, what: "invalid sealed topology" }),
            status => panic!("hull reader {status:?}"),
        }
        store.truncate(k::p3_hull_words(store[0], store[1], store[2]).unwrap() as usize);
        Ok(Self::project(store))
    }
}

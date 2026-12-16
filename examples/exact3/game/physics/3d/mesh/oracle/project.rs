pub fn check() {
    for (i, row) in include_str!("tables.txt").lines().enumerate() {
        let mut it = row.split_whitespace();
        let tag = it.next().unwrap();
        let [n, t, status]: [usize; 3] = std::array::from_fn(|_| it.next().unwrap().parse().unwrap());
        let mut words = it.map(|word| u32::from_str_radix(word, 16).unwrap());
        let points = (0..n)
            .map(|_| {
                let [x, y, z] = std::array::from_fn(|_| f32::from_bits(words.next().unwrap()));
                V::new(x, y, z)
            })
            .collect();
        let triangles = (0..t)
            .map(|_| std::array::from_fn(|_| words.next().unwrap()))
            .collect();
        match TriMesh3D::seal(points, triangles) {
            Ok(value) => {
                assert_eq!(status, 0, "{tag} #{i}");
                let (v, f) = value.topology();
                assert_eq!((v.len(), f.len()), (n, t));
                assert_eq!(v, value.vertices);
                assert_eq!(f, value.triangles);
                assert!(value.sealed_rows().into_iter().eq(words), "{tag} #{i}");
            }
            Err(StepError::Invalid(reason)) => {
                let messages = ["", "empty triangle mesh", "nonfinite scalar", "triangle index",
                    "triangle area", "nonmanifold mesh edge", "mesh winding"];
                assert_eq!(reason, messages[status], "{tag} #{i}");
            }
            Err(other) => panic!("{tag} #{i}: {other:?}"),
        }
    }
}

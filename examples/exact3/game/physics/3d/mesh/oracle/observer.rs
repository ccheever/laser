// Identical observer in the unmodified and projected modules. No private
// representation assumptions, including about the order of the nodes.
#[test]
fn mesh_runtime_observer() {
    use exact_game_data::{Reader, Writer};
    let mesh = TriMesh3D::seal(
        vec![V::ZERO, V::Z, V::X, V::X + V::Z, V::X * 3.0, V::X * 4.0, V::X * 3.0 + V::Z],
        vec![[0, 1, 2], [1, 3, 2], [4, 6, 5]],
    ).unwrap();
    let mut schema = Writer::new();
    TriMesh3D::shape().encode(&mut schema);
    let mut bytes = Writer::new();
    mesh.encode(&mut bytes);
    let decoded = TriMesh3D::decode(&mut Reader::new(bytes.as_bytes())).unwrap();
    println!("M schema {:?} bytes {:?}", schema.as_bytes(), bytes.as_bytes());
    println!("M {:?} {:?}", decoded.topology(), decoded.triangle_clusters());
    for feature in 0..7 {
        println!("M {} {}", feature, admits(&decoded, 0, feature, V::ZERO, V::Y));
    }
    let axes = [V::X, V::Y, V::Z];
    let floor = Geometry { kind: Kind::Mesh(Shared::new(decoded)), centre: V::ZERO, axes };
    let other = Geometry { kind: Kind::Round { radius: 0.4, half: 0.0 },
        centre: V::new(0.25, 0.35, 0.25), axes };
    let bounds = Aabb { min: V::new(-1., -1., -1.), max: V::new(5., 1., 1.) };
    mesh.query_triangles(&floor, Pose::IDENTITY, bounds, |tri| {
        println!("M tri {:?}", tri.map(|p| p.0.map(f64::to_bits)));
    });
    let (a, b) = (floor.part(0), other.part(0));
    let mut scratch = GeoScratch::default();
    let p = super::contact(&a, &b, V::ZERO, 0.005, &mut scratch);
    println!("M contact {:?} {} {}", p.n, p.count, scratch.triangle_tests);
    let cuboid = Geometry { kind: Kind::Box(V::new(0.2, 0.2, 0.2)),
        centre: V::new(0.25, 0.19, 0.25), axes };
    let clip = super::contact(&a, &cuboid.part(0), V::ZERO, 0.005, &mut scratch);
    println!("M clip {:?} {} {}", clip.n, clip.count, scratch.triangle_tests);
    let source = super::source_contact(Some(0), &a, &b, (V::ZERO, 0.005), &mut scratch);
    println!("M source {:?} {} {}", source.n, source.count, scratch.triangle_tests);
    let swept = super::sweep_regions(&a, &b, (1., V::ZERO, 0.005), None, &mut scratch,
        |n, t, eps, share| {
            println!("M rank {n:?} {t:?} {eps:?} {share:?}");
            (-1.0, -2.0 + n.x)
        },
        |n, gap, eps, share, _| println!("M winner {n:?} {gap:?} {eps:?} {share:?}"));
    assert!(swept);
}

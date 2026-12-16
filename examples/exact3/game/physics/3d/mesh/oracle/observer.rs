// Identical observer in the unmodified and projected modules. No private
// representation assumptions, including about the order of the nodes.
#[test]
fn mesh_runtime_observer() {
    use exact_game_data::{Reader, Writer};
    let xyz = |p: V| [p.x,p.y,p.z].map(f32::to_bits);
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
    println!("M {:?} {:?}", decoded.topology().0.iter().copied().map(xyz).collect::<Vec<_>>(), decoded.triangle_clusters());
    for feature in 0..7 {
        println!("M {} {}", feature, admits(&decoded, 0, feature, V::ZERO, V::Y));
    }
    let table = Shapes3D::seal(Vec::new(), vec![mesh.clone(), decoded.clone()]).unwrap();
    for entry in table.meshes.iter() {
        for f in 0..3 {
            println!("M incident {}",admits(entry,1,f,V::ZERO,V::Y));
        }
        let (vertices, faces) = entry.topology();
        let bits: Vec<_> = vertices.iter().map(|v| [v.x, v.y, v.z].map(f32::to_bits)).collect();
        println!("M directory {bits:?} {faces:?}");
    }
    let axes = [V::X, V::Y, V::Z];
    let floor = Geometry { kind: Kind::Mesh(Shared::new(decoded)), centre: V::ZERO, axes };
    let other = Geometry { kind: Kind::Round { radius: 0.4, half: 0.0 },
        centre: V::new(0.25, 0.35, 0.25), axes };
    let bounds = Aabb { min: V::new(-1., -1., -1.), max: V::new(5., 1., 1.) };
    mesh.query_triangles(&floor, Pose::IDENTITY, bounds, |tri| {
        println!("M tri {:?}", tri.map(|p| p.0.map(f64::to_bits)));
    });
    for bits in [0u32,0x80000000,0x7f800000,0xff800000,0x7fc00123,1,0x80000001] {
        for i in 0..3 {
            let mut values = [0.0;3];
            values[i]=f32::from_bits(bits);
            let v = V::new(values[0], values[1], values[2]);
            for (q,n) in [(v,V::Y),(V::ZERO,v)] {
                for feature in 0..7 {
                    println!("M admission {bits} {i} {feature} {}", admits(&mesh, 0, feature, q, n));
                }
            }
            for request in [Aabb { min:v, ..bounds }, Aabb { max:v, ..bounds }] {
                let mut corners=Vec::new();
                mesh.query_triangles(&floor, Pose::IDENTITY, request, |tri| {
                    corners.push(tri.map(|p| p.0.map(f64::to_bits)));
                });
                println!("M bounds {bits} {i} {corners:?}");
            }
        }
    }
    let (a, b) = (floor.part(0), other.part(0));
    let mut scratch = GeoScratch::default();
    let p = super::contact(&a, &b, V::ZERO, 0.005, &mut scratch);
    println!("M contact {:?} {} {}", xyz(p.n), p.count, scratch.triangle_tests);
    let cuboid = Geometry { kind: Kind::Box(V::new(0.2, 0.2, 0.2)),
        centre: V::new(0.25, 0.19, 0.25), axes };
    println!("M covers {} {}",a.covers(&b),a.covers(&cuboid.part(0)));
    let clip = super::contact(&a, &cuboid.part(0), V::ZERO, 0.005, &mut scratch);
    println!("M clip {:?} {} {}", xyz(clip.n), clip.count, scratch.triangle_tests);
    let source = super::source_contact(Some(0), &a, &b, (V::ZERO, 0.005), &mut scratch);
    println!("M source {:?} {} {}", xyz(source.n), source.count, scratch.triangle_tests);
    let swept = super::sweep_regions(&a, &b, (1., V::ZERO, 0.005), None, &mut scratch,
        |n, t, eps, share| {
            println!("M rank {:?} {:?} {} {}",xyz(n),t.map(xyz),eps.to_bits(),share.to_bits());
            (-1.0, -2.0 + n.x)
        },
        |n, gap, eps, share, _| println!("M winner {:?} {} {} {}",xyz(n),gap.to_bits(),eps.to_bits(),share.to_bits()));
    assert!(swept);
    for bits in [0u32,0x80000000,0x7f800000,0xff800000,0x7fc00123,1,0x80000001] {
        let x=f32::from_bits(bits);
        for args in [(x,V::ZERO,0.005),(1.,V::ZERO,x),
                     (1.,V::new(x,0.,0.),0.005),(1.,V::new(0.,x,0.),0.005),
                     (1.,V::new(0.,0.,x),0.005)] {
            let found=super::sweep_regions(&a,&b,args,None,&mut scratch,
                |n,t,eps,share| {
                    println!("M axis {:?} {:?} {} {}",xyz(n),t.map(xyz),eps.to_bits(),share.to_bits());
                    (-1., -2. + n.x)
                },
                |n,gap,eps,share,_| println!("M sweep {:?} {} {} {}",xyz(n),gap.to_bits(),eps.to_bits(),share.to_bits()));
            println!("M sweep {bits} {found}");
        }
    }
}

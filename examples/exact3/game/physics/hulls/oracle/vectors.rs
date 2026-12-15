use exact_game_physics_3d::ConvexHull3D;
use exact_game_physics_hulls::AddedHulls;
fn main() {
    println!("@export_abi\npub fn test_dimensions() -> bool:");
    for (r, h) in [
        (1., 2.),
        (0., 2.),
        (-1., 1.),
        (f32::NAN, 1.),
        (1., f32::INFINITY),
        (1., 0.),
    ] {
        let result = ConvexHull3D::prism(r, h);
        println!("\tif hu_dimensions(radius: f32_from_bits({}), height: f32_from_bits({}))!={}: return false",r.to_bits(),h.to_bits(),result.is_err() as u32);
    }
    println!("\treturn true");
    hulls();
    #[cfg(hull_libm)]
    exact_game_physics_hulls::math::report();
}
use exact_game_data::{Data, Reader};
use exact_game_math::Vec3 as V;
use exact_game_physics_3d::StepError;
fn cloud(n: u32) -> Vec<V> {
    (0..n)
        .map(|i| {
            if i < 8 {
                V::new(
                    if i & 1 == 0 { -1. } else { 1. },
                    if i & 2 == 0 { -1. } else { 1. },
                    if i & 4 == 0 { -1. } else { 1. },
                )
            } else {
                V::new(i as f32 / 128., 0.2, 0.3)
            }
        })
        .collect()
}
fn hulls() {
    for (i, (r, h)) in [(1., 2.), (2.1, 0.3), (1e-35, 1e-35), (0., 1.)]
        .into_iter()
        .enumerate()
    {
        let got = ConvexHull3D::prism(r, h);
        println!("@export_abi\npub fn test_prism{i}() -> bool:\n\tvar b: FixedArray[u32,4354]=fixed_new()\n\tlet e=hu_prism(radius: f32_from_bits({}), height: f32_from_bits({}), edit dst: b.as_mut_slice())",r.to_bits(),h.to_bits());
        answer(got, true);
    }
    let mut mixed = cloud(11);
    mixed.extend(cloud(4));
    mixed.reverse();
    let mut inputs = vec![
        cloud(8),
        mixed,
        cloud(4),
        cloud(3),
        vec![V::ZERO; 65],
        vec![V::new(f32::INFINITY, 0., 0.)],
        vec![V::ZERO, V::X, V::Y, V::Z, V::new(-0., -0., -0.)],
        vec![V::ZERO, V::X, V::Y, V::Z * 1e-13],
        vec![V::ZERO, V::X, V::Y, V::Z * 1e-11],
    ];
    let mut seed = 124u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    for _ in 0..3 {
        inputs.push((0..10).map(|_| V::new(next(), next(), next())).collect());
    }
    let sphere: Vec<V> = (0..50)
        .map(|_| {
            let v = V::new(next() - 0.5, next() - 0.5, next() - 0.5);
            v.normalize_or_zero()
        })
        .collect();
    // A simplicial hull of 34 vertices has 64 faces. The next
    // vertex makes the builder encounter face 65.
    inputs.push(sphere[..34].to_vec());
    inputs.push(sphere[..35].to_vec());
    for (i, p) in inputs.into_iter().enumerate() {
        println!("@export_abi\npub fn test_points{i}() -> bool:\n\tvar b: FixedArray[u32,4354]=fixed_new()\n\tvar w: FixedArray[u64,4]=fixed_new()\n\tvar src: FixedArray[u32,{}]=fixed_new()",p.len()*3);
        for (j, f) in p.iter().flat_map(|v| [v.x, v.y, v.z]).enumerate() {
            if f.to_bits() != 0 {
                println!("\tsrc[{j}]={}", f.to_bits())
            }
        }
        println!("\tlet e=hu_build(src: src.as_slice(), edit dst: b.as_mut_slice(), edit work: w.as_mut_slice())");
        if i == 0 {
            println!("\tif w[0]!=56 or w[1]==0 or w[2]==0 or w[3]==0: return false");
        }
        let n = p.len();
        let result = ConvexHull3D::from_points(p);
        if n == 34 {
            let bytes = exact_game_data::encode(result.as_ref().unwrap());
            let mut reader = Reader::new(&bytes);
            Vec::<V>::decode(&mut reader).unwrap();
            assert_eq!(Vec::<Vec<u32>>::decode(&mut reader).unwrap().len(), 64);
        } else if n == 35 {
            assert!(matches!(
                result,
                Err(StepError::Capacity {
                    field: "point hull faces",
                    required: 65,
                    limit: 64
                })
            ));
        }
        answer(result, false);
    }
    // Also compared via the native ABI beyond Pilot's single-test fuel.
    let edge = cloud(64);
    for p in [edge, sphere] {
        println!(
            "// large {:?}",
            ConvexHull3D::from_points(p).map(|v| exact_game_data::encode(&v))
        );
    }
}
fn answer(got: Result<ConvexHull3D, StepError>, prism: bool) {
    match got {
        Ok(h) => {
            let bytes = exact_game_data::encode(&h);
            let mut r = Reader::new(&bytes);
            let vertices = Vec::<V>::decode(&mut r).unwrap();
            let faces = Vec::<Vec<u32>>::decode(&mut r).unwrap();
            println!("\tif e!=0 or hu_sealed(prism: {prism}, ok: true)!=0 or b[0]!={} or b[1]!={}: return false",vertices.len(),faces.len());
            let mut words = vec![];
            for v in vertices {
                words.extend([v.x.to_bits(), v.y.to_bits(), v.z.to_bits()]);
            }
            for f in faces {
                words.push(u32::try_from(f.len()).unwrap());
                words.extend(f);
            }
            let text = words
                .iter()
                .flat_map(|i| i.to_le_bytes())
                .map(|b| format!("\\x{b:02x}"))
                .collect::<String>();
            println!("\treturn hu_equal(b: b.as_slice(), expected: b\"{text}\")");
        }
        Err(e) => {
            println!("\t// {e:?}");
            let code = match e {
                StepError::Capacity {
                    field: "point hull points",
                    ..
                } => 2,
                StepError::Capacity { .. } => 5,
                StepError::Invalid(s) if s.starts_with("nonfinite") => 3,
                StepError::Invalid(s) if s.starts_with("too few") => 4,
                StepError::Invalid(s) if s.starts_with("invalid prism") => 1,
                _ if prism => 8,
                _ => 6,
            };
            if code == 8 {
                println!("\treturn e==0 and hu_sealed(prism: true, ok: false)==8");
            } else {
                println!("\treturn e=={code}");
            }
        }
    }
}

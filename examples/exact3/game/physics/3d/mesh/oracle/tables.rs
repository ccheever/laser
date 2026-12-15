use exact_game_math::Vec3 as V;
use exact_game_physics_3d::{StepError, TriMesh3D};
use mesh_sample::TriMesh3D as Sample;

fn emit(label: &str, vertices: Vec<V>, ids: Vec<[u32; 3]>) {
    let reference = TriMesh3D::seal(vertices.clone(), ids.clone());
    let observed = Sample::seal(vertices.clone(), ids.clone());
    let (status, words) = match (reference, observed) {
        (Ok(a), Ok(b)) => {
            assert_eq!(a.topology(), b.topology());
            assert_eq!(a.triangle_clusters(), b.triangle_clusters());
            b.probe_features(label);
            (0, b.sealed_rows())
        }
        (Err(StepError::Invalid(why)), Err(StepError::Invalid(same))) => {
            assert_eq!(why, same);
            let code = match why {
                "empty triangle mesh" => 1,
                "nonfinite scalar" => 2,
                "triangle index" => 3,
                "triangle area" => 4,
                "nonmanifold mesh edge" => 5,
                "mesh winding" => 6,
                _ => panic!("{why}"),
            };
            (code, vec![])
        }
        _ => panic!("inconsistent seal"),
    };
    print!("{label} {} {} {status}", vertices.len(), ids.len());
    for point in vertices {
        for x in [point.x, point.y, point.z] {
            print!(" {:08x}", x.to_bits());
        }
    }
    for tri in ids {
        for x in tri {
            print!(" {x:08x}");
        }
    }
    for x in words {
        print!(" {x:08x}");
    }
    println!();
}

fn main() {
    let mut w = include_str!("mesh_tables.hex")
        .split_whitespace()
        .map(|x| u32::from_str_radix(x, 16).unwrap());
    while let Some(n) = w.next() {
        let t = w.next().unwrap();
        let vertices = (0..n)
            .map(|_| {
                let [x, y, z] = std::array::from_fn(|_| f32::from_bits(w.next().unwrap()));
                V::new(x, y, z)
            })
            .collect();
        let ids = (0..t)
            .map(|_| std::array::from_fn(|_| w.next().unwrap()))
            .collect();
        emit("fixture", vertices, ids);
    }
    let tri = vec![V::ZERO, V::X, V::Y, V::Z, V::ONE];
    let tables = [
        vec![],
        vec![[0, 1, 5]],
        vec![[5, 1, 2]],
        vec![[0, 5, 2]],
        vec![[0, u32::MAX, 2]],
        vec![[1, 1, 1]],
        vec![[0, 1, 2], [0, 1, 3]],
        vec![[0, 1, 2], [1, 0, 3], [0, 1, 4]],
        vec![[0, 1, 2]],
        vec![[0, 1, 2], [2, 1, 3]],
        vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]],
    ];
    for ids in tables {
        emit("edge", tri.clone(), ids);
    }
    for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        emit(
            "invalid",
            vec![V::ZERO, V::X, V::Y, V::new(0., 0., x)],
            vec![[0, 1, 2]],
        );
    }
    for point in [V::new(f32::NAN,0.,0.), V::new(0.,f32::INFINITY,0.)] {
        emit("invalid",vec![V::ZERO,V::X,V::Y,point],vec![[0,1,2]]);
    }
    // Two products cancel across a unit residual that binary64 addition loses.
    emit("residual",vec![V::new(2f32.powi(80),0.,0.),V::new(1.,1.,0.),V::Y],vec![[0,1,2]]);
    // All three winding orders from tests/unit/mesh_seals.rs.
    let line = vec![
        V::new(-16_777_216., -50_331_648., 0.),
        V::new(1., 3., 0.),
        V::new(3., 9., 0.),
    ];
    for winding in [[0, 1, 2], [2, 0, 1], [0, 2, 1]] {
        emit("collinear", line.clone(), vec![winding]);
    }
    for k in [f32::from_bits(1), f32::MIN_POSITIVE, 1., 1e20, f32::MAX] {
        emit("scale", vec![V::ZERO, V::X * k, V::Y * k], vec![[0, 1, 2]]);
    }
    let mut state = 0x1188u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state as i32 as f32) / 268435456.
    };
    for _ in 0..24 {
        let mut p = || V::new(next(), next(), next());
        emit("seed", vec![p(), p(), p(), p()], vec![[0, 1, 2], [2, 1, 3]]);
    }
    for z in [0., 1e-6, 2e-6, 2.5e-6, 0.01] {
        emit(
            "fan",
            vec![V::ZERO, V::X, V::Y, -V::X, V::new(0., -1., z)],
            vec![[0, 1, 2], [0, 2, 3], [0, 3, 4], [0, 4, 1]],
        );
    }
    // Make the two cluster predicates independently binding.
    for z in [1e-6, f32::from_bits(1e-6f32.to_bits()+1), 2e-6] {
        emit("boundary",vec![V::ZERO,V::X*0.25,V::Y*0.25,V::new(0.,-0.25,z)],vec![[0,1,2],[1,0,3]]);
    }
    emit("reverse",vec![V::ZERO,V::X,V::Y,V::new(0.5,1.,0.)],vec![[0,1,2],[1,0,3]]);
    emit("crease",vec![V::ZERO,V::X,V::Y,V::new(0.,-1.,1.)],vec![[0,1,2],[1,0,3]]);
    emit("crease",vec![V::ZERO,V::X,V::Y,V::new(0.,-1.,1.),V::new(-1.,0.,1.)],vec![[0,1,2],[1,0,3],[0,2,4]]);
    emit("crease",vec![V::ZERO,V::X,V::Y,V::new(0.,-1.,1.),V::new(-1.,0.,1.),V::new(0.5,0.5,0.)],vec![[0,1,5],[0,5,2],[1,0,3],[0,2,4]]);
    // Opposite vertex lies exactly on the binary64 concavity threshold.
    emit("angle",vec![V::ZERO,V::X,V::new(0.,22.,-1.),V::new(0.,0.00022022715711500496,-7.543420640736265e-14)],vec![[1,0,3],[0,1,2]]);
    // In binary64 the unit normal dotted with the shared endpoint
    // rounds to 2^-11. A shared endpoint must never decide concavity.
    let (x,y)=(3533265436672.,3273863200768.);
    emit("shared",vec![V::ZERO,V::new(x,y,0.),V::Z,V::new(-y,x,0.)],vec![[1,0,3],[0,1,2]]);
    emit("admission",vec![V::ZERO,V::X*4e-5,V::Y],vec![[0,1,2]]);
    emit("negative_zero",vec![V::splat(-0.),-V::X,V::Y],vec![[0,1,2]]);
    emit("negative_ratio",vec![V::splat(-0.),-V::X*10.,V::Y],vec![[0,1,2]]);
    emit("touch",vec![V::new(0.,-1.,0.),V::new(2.,-1.,0.),V::new(0.,1.,0.)],vec![[0,1,2]]);
}

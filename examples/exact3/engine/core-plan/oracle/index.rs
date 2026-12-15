// The index is pub(crate). Compile its unchanged source with its private
// includes alongside the linked library to inspect the split and error paths.
extern crate alloc;
extern crate exact_core_plan;

mod pinned {
    include!(concat!(
        env!("RUST_TREE"),
        "/engine/core-plan/src/lists/index/geometry.rs"
    ));

    include!("traces.rs");
    fn status(error: &IndexError) -> u32 {
        match error {
            IndexError::InvalidHeight => 1,
            IndexError::InvalidGeometry => 2,
            IndexError::DuplicateKey(_) => 3,
            IndexError::UnknownKey(_) => 4,
            IndexError::ExtentOverflow => 5,
            IndexError::CapacityOverflow => 6,
            IndexError::GenerationExhausted => 7,
        }
    }

    pub fn vectors() {
        let source = include_str!(concat!(
            env!("RUST_TREE"),
            "/engine/core-plan/src/lists/index/geometry.rs"
        ));
        let test = source
            .split("fn growing_either_end_keeps_the_membership_in_place()")
            .nth(1)
            .unwrap();
        let height: f64 = test
            .split("SizeIndex::new(")
            .nth(1)
            .unwrap()
            .split(')')
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let names: Vec<_> = test
            .split("Rc::from(\"")
            .skip(1)
            .map(|s| s.split('"').next().unwrap())
            .collect();
        assert_eq!(names.len(), 2);
        let mut idx = SizeIndex::new(height).unwrap();
        idx.replace_keys(vec![Rc::from(names[0])], None).unwrap();
        for method in test
            .split("for push in [")
            .nth(1)
            .unwrap()
            .split(']')
            .next()
            .unwrap()
            .split(", ")
        {
            idx.arm();
            match method {
                "SizeIndex::push_front" => idx.push_front(Rc::from(names[1])),
                "SizeIndex::push_back" => idx.push_back(Rc::from(names[1])),
                _ => panic!("unexpected push"),
            }
            .unwrap();
            edge_trace(height, &names, method);
            let at = idx.position(names[1]).unwrap();
            let total = idx.total_height();
            let middle = idx.prefix(1).unwrap();
            idx.rollback();
            println!(
                "edge {} {} {} {} {} {} {} {}",
                height.to_bits(),
                names[0],
                names[1],
                at,
                middle.to_bits(),
                total.to_bits(),
                idx.total_height().to_bits(),
                idx.len()
            );
        }
        let mut seed = 0xc07e_57a1_600d_0042u64;
        for x in [
            height,
            -1.0,
            -0.0,
            0.0,
            f64::MIN_POSITIVE,
            f64::from_bits(1),
            f64::MAX,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
        ]
        .into_iter()
        .chain((0..32).map(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            f64::from_bits(seed)
        })) {
            let code = SizeIndex::new(x).err().as_ref().map_or(0, status);
            let port = valid_geometry(x).err().as_ref().map_or(0, status);
            println!("valid {} {code} {port}", x.to_bits());
        }
        for (lo, hi, left, right) in [
            (0., 88., height, height),
            (4., 7., 0., 3.),
            (2., 8., 5., 0.),
            (3., 4., 1.5, 0.5),
            (0., 4., 1., 3.),
        ] {
            let mut t = SumTree::empty(2).unwrap();
            t.sums[2] = left;
            t.sums[3] = right;
            let split = t.split(1, lo, hi);
            println!(
                "split {} {} {} {} {}",
                lo.to_bits(),
                hi.to_bits(),
                left.to_bits(),
                right.to_bits(),
                split.to_bits()
            );
        }
        for (epoch, generation) in [(1, 1), (0, 1), (1, 0), (2, 2), (u64::MAX, 1)] {
            let ok = idx
                .set_measured_height_at(0, MeasurementToken { epoch, generation }, height)
                .unwrap();
            println!("token {epoch} {generation} {}", u8::from(ok));
        }
    }
}

fn main() {
    pinned::vectors();
    pinned::traces();
}

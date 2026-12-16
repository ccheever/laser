// Append to the scratch integrated overlap.rs. Reserve the final four
// words of the original address space mathematically. No indexing into
// this unused tail occurs before K asks for pages.
#[test]
fn migration_and_cross_page_order() {
    use exact_game_core::*;
    struct Unit;
    impl Grid for Unit {
        const CELL: f32 = 1.;
        const COARSE: u32 = 8;
    }
    impl Game for Unit {
        type Args = ();
        fn registration() -> Registration {
            Registration::new()
        }
        fn setup(_: &mut World, _: &()) {}
        fn tick(_: &mut World, _: &Input, _: &()) {}
    }
    let mut sim = Sim::new::<Unit>((), 17, Identity::default()).unwrap();
    sim.edit(|w| {
        let mut packed = OverlapGrid::<Unit>::default();
        let bb = |x: f32, r: f32| Aabb {
            min: Vec3::new(x - r, -r, -r),
            max: Vec3::new(x + r, r, r),
        };
        let zero = Vec3::ZERO;
        packed.update(
            w,
            Entity {
                index: 0,
                generation: 4,
            },
            bb(0., 0.),
            zero,
        );
        let mut paged = packed.clone();
        paged.used = u32::MAX - 3;
        let next = Entity {
            index: 65536,
            generation: 6,
        };
        for g in [&mut packed, &mut paged] {
            g.update(w, next, bb(0., 0.), zero);
        }
        assert!(packed.pages.is_none());
        assert!(paged.pages.is_some());
        assert_eq!(paged.neighbors(0), [65536]);
        assert_eq!(paged.neighbors(65536), [0]);
        let ids: Vec<_> = (0..128u32)
            .map(|i| ((i % 4) * 0x40000000) | (i / 4))
            .chain([65536, 65537, 0xffff0001])
            .collect();
        let mut seq = 31u64;
        for step in 0..2000 {
            seq = seq.wrapping_mul(6364136223846793005).wrapping_add(1);
            let id = ids[(seq >> 32) as usize % ids.len()];
            let x = (((seq >> 18) % 101) as i32 - 50) as f32 * 0.125;
            let r = ((seq >> 12) % 5) as f32 * 0.125;
            let b = bb(x, r);
            let m = Vec3::splat(((seq >> 8) % 4) as f32 * 0.25);
            let e = Entity {
                index: id,
                generation: step / 400,
            };
            for g in [&mut packed, &mut paged] {
                if seq % 9 == 0 {
                    g.remove(id);
                } else {
                    g.update(w, e, b, m);
                }
            }
            if step % 97 == 0 {
                paged = paged.clone();
            }
            for &i in &ids {
                assert_eq!(
                    packed.neighbors(i),
                    paged.neighbors(i),
                    "step {step} id {i}"
                );
            }
            let query = bb(x, 1.25);
            let hits = |g: &OverlapGrid<Unit>| {
                let mut v = Vec::new();
                g.query(w, query, |e| v.push(e));
                v
            };
            assert_eq!(hits(&packed), hits(&paged), "query {step}");
        }
        println!(
            "2000 cross-page edits, 262000 ordered adjacency comparisons, 2000 queries matched"
        );
    });
}

// Include this seed after the private Values and Map fixture declarations.
struct HashSlots;

impl exact_game_core::Game for HashSlots {
    type Args = bool;
    fn registration() -> Registration {
        Registration::new().list(list()).paged::<Values>()
    }

    fn setup(w: &mut World, full: &bool) {
        if *full {
            w.insert_resource(Values { values: (0..7).collect() });
            w.insert_resource(Map { values: PagedMap::new() });
        }
    }

    fn tick(_: &mut World, _: &Input, _: &bool) {}
}

#[test]
fn missing_page_and_cached_ordinary() {
    for filled in [false, true] {
        let mut sim = Sim::new::<HashSlots>(filled, 1, Identity::default()).unwrap();
        let mut seed = 17_u32;
        for _ in 0..12 {
            let digest = sim.hash();
            assert_eq!(sim.hash(), digest);
            assert_eq!(sim.hash_uncached(), digest);
            if filled {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                sim.edit(|w| {
                    w.resource_mut::<Map>().values.insert(seed as i32, seed);
                });
            }
        }
    }
}

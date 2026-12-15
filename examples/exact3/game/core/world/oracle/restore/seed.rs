// Uses the same registered ordinary and paged slots as the hash seed.
#[test]
fn restore_empty_unchanged_and_replaced() {
    let mut seed = 0x8273_abcd_u32;
    for filled in [false, true] {
        let mut sim = Sim::new::<HashSlots>(filled, 1, Identity::default()).unwrap();
        sim.hold_confirmation();
        let original = sim.hash();
        let checkpoint = sim.checkpoint();
        for mask in 0..8 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            sim.edit(|w| {
                if mask & 1 != 0 {
                    w.insert_resource(Values { values: [seed].into_iter().collect() });
                }
                if mask & 2 != 0 {
                    let mut values = PagedMap::new();
                    values.insert(-1, seed);
                    w.insert_resource(Map { values });
                }
            });
            if mask & 4 != 0 {
                let known = sim.hash();
                let fork = sim.checkpoint().open();
                assert_eq!(fork.hash(), known);
            }
            sim.restore(&checkpoint).unwrap();
            assert_eq!(sim.hash(), original);
        }
    }
}

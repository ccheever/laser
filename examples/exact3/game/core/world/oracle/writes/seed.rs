#[test]
fn repeat_first_and_checkpoint_writes() {
    let mut sim = Sim::new::<HashSlots>(true, 1, Identity::default()).unwrap();
    sim.hold_confirmation();
    let mut seed = 0xfeab_9231_u32;
    for n in 1..=8 {
        let before = sim.hash();
        let saved = (n % 2 == 0).then(|| sim.checkpoint());
        sim.edit(|w| {
            let mut payload = w.resource_mut::<Map>();
            for i in 0..n {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                payload.values.insert(i, seed);
            }
        });
        assert_ne!(sim.hash(), before);
        assert_eq!(sim.hash(), sim.hash_uncached());
        if let Some(saved) = saved {
            assert_eq!(saved.open().hash(), before);
            sim.restore(&saved).unwrap();
            assert_eq!(before, sim.hash());
        }
    }
}

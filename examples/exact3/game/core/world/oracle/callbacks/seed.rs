#[test]
fn seeded_cost() {
    let mut seed = 193u32;
    for size in [0u32, 1, 2, 7, 9, 15, 31, 33, 63, 64] {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let repeat = seed & 1 != 0;
        let ticks = 1 + (seed >> 8) % 9;
        let mut sim = Sim::new::<CostGame>(size, 1, Identity::default()).unwrap();
        if repeat { sim.inject(Fault::RepeatedScratchClear); }
        sim.step(ticks as u64);
        record(0, size, repeat as u32, ticks, sim.counters().scratch_clears());
    }
}


// Included in the original content.rs module with access to NoContentSetup.
// The setup hook refuses the changed value if open or load reruns setup.
pub fn record_loaded() {
    for (bytes, ticks) in [(2, 1), (0, 3), (u32::MAX, 2)] {
        let mut sim = start::<NoContentSetup>(1);
        sim.set_args(Args { bytes });
        sim.step(ticks);
        let opened = sim.checkpoint().open();
        let mut loaded = Sim::load::<NoContentSetup>(&sim.save()).unwrap();
        let different = sim.lifetime() != opened.lifetime() && sim.lifetime() != loaded.lifetime()
            && opened.lifetime() != loaded.lifetime();
        let confirmed = loaded.confirmed_through().map_or(0, |tick| tick.0 + 1);
        let restored = loaded.tick().0;
        loaded.step(1);
        println!("loaded {bytes} {ticks} {} {restored} {different} {confirmed} {}",
                 opened.tick().0, loaded.tick().0);
    }
}


// Included beside Brittle in the unchanged poison fixture module.
pub fn record_retries() {
    for ticks in [0, 2, 7] {
        let (mut sim, entities) = started(ticks);
        let settings = Settings::default();
        sim.present(&settings);
        let serial = sim.looks().serial();
        let mut view = View::default();
        VIEW_LOOKS.set(&["touchy"]);
        sim.view(&mut view, &settings);
        let camera = view.camera().unwrap().0.to_owned();
        sim.step(1);
        PANIC_IN.set("present");
        assert_eq!(panics(|| { sim.present(&settings); }).unwrap(), "a present panics");
        PANIC_IN.set("view");
        assert_eq!(panics(|| { sim.view(&mut view, &settings); }).unwrap(), "a view panics");
        PANIC_IN.set("");
        let held_x = view.camera().unwrap().0.pose.translation.x.to_bits();
        let held = *view.camera().unwrap().0 == camera;
        VIEW_LOOKS.set(&["steady", "touchy"]);
        PANIC_ON_COMPARE.set(true);
        assert_eq!(panics(|| { sim.view(&mut view, &settings); }).unwrap(), "a comparison panics");
        let armed = PANIC_ON_COMPARE.get();
        let observed = view.looks().serial();
        VIEW_LOOKS.set(&[]);
        sim.step(1);
        let report = sim.present(&settings);
        sim.view(&mut view, &settings);
        let changed = *view.camera().unwrap().0 != camera;
        let reset = view.looks().starts_over(observed);
        let empty = view.looks().is_empty();
        let delta = sim.looks().serial() - serial;
        let mut shown = 0u64;
        for entity in &entities {
            shown = shown * 31 + u64::from(sim.looks().get::<Shown>(*entity).unwrap().0);
        }
        let final_x = view.camera().unwrap().0.pose.translation.x.to_bits();
        println!("retry {ticks} {} {delta} {shown} {held} {changed} {armed} {reset} {empty} {} {held_x} {final_x}",
                 report.scopes_rerun, sim.tick().0);
    }
}

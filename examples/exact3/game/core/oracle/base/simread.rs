include!("simfield.rs");

fn main() {
    let mut sim = Sim::new::<Field>(6, 1, Identity::default()).unwrap();
    let settings = Settings::default();
    let mut view = View::new(ViewId(7), Size {width: 390.0, height: 844.0}, 3.0);
    let mut prior = Revision(0);
    let mut serial = 0;
    for frame in 0..4 {
        if frame == 1 || frame == 3 {
            sim.edit(|world| {
                for (i, (_, mut transform)) in world.query::<&mut Transform>().iter().enumerate() {
                    if i == 2 || i == 4 {
                        transform.0.translation.x = frame as f32;
                    }
                }
            });
        }
        sim.step(frame % 2);
        sim.present(&settings);
        sim.view(&mut view, &settings);
        let world = sim.world();
        let pages = world.pages::<WorldPose>();
        let changed = pages.changed(prior).collect::<Vec<_>>();
        let range = world.changed_pages::<WorldPose>(prior).next().map_or(0..0, |p| p.1);
        let (page, words, whole) = changed.first().copied().unwrap_or((0, [0; 8], false));
        for n in [
            world.revision().0, sim.tick().0, sim.looks().serial(), sim.looks().reset_serial(),
            view.looks().serial(), view.looks().reset_serial(), pages.rows() as u64,
            changed.len() as u64, page as u64, words[0], whole as u64,
            range.start as u64, range.end as u64,
            pages.get(2).unwrap().0.translation.x.to_bits() as u64,
            sim.looks().starts_over(serial) as u64,
            view.presentation_generation().is_some() as u64,
        ] {
            println!("{n}");
        }
        prior = world.revision();
        serial = sim.looks().serial();
    }
}

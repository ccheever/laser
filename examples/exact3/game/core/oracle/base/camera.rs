const TAPED: bool = false;
include!("scene.rs");

fn main() {
    for rig in [false, true] {
        let (mut sim, mut view) = scene(Mode { rig, hand: false, cut: false });
        for (frame, (n, hand, cut)) in [
            (0, false, false), (1, false, false), (0, false, false),
            (1, true, false), (1, false, false), (1, true, true),
            (1, true, false), (1, false, false)
        ].into_iter().enumerate() {
            if frame >= 3 {
                sim.edit(|w| {
                    let mut mode = w.resource_mut::<Mode>();
                    mode.hand = hand;
                    mode.cut = cut;
                });
            }
            advance(&mut sim, &mut view, n);
            let current = view.camera().map(|(camera, _)| camera);
            let before = view.camera().and_then(|(_, before)| before);
            let bits = |c: &Camera| c.pose.translation.x.to_bits();
            for value in [current.is_some() as u32, current.map_or(0, bits),
                          before.is_some() as u32, before.map_or(0, bits),
                          view.rig_moving() as u32, sim.tick().0 as u32] {
                println!("{value}");
            }
        }
    }
}

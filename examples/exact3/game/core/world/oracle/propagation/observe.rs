use exact_game_core::*;

struct Sample;
impl Game for Sample {
    type Args = ();
    fn registration() -> Registration { Registration::new() }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

pub fn observe() {
    let mut sim = Sim::new::<Sample>((), 42, Identity::default()).unwrap();
    sim.hold_confirmation();
    let (parent, child) = sim.edit(|world| {
        let at = |x| {
            let mut t = Transform::default();
            t.0.translation.x = x;
            t
        };
        let parent = world.spawn(at(10.0));
        let child = world.spawn(at(1.0));
        world.set_parent(child, Some(parent)).unwrap();
        world.propagate();
        assert_eq!(world.require::<WorldPose>(child).0.translation.x, 11.0);
        world.propagate();
        (parent, child)
    });
    let checkpoint = sim.checkpoint();
    for x in [2.0, -4.0, 0.125] {
        sim.edit(|world| {
            world.set_parent(child, None).unwrap();
            world.require_mut::<Transform>(child).0.translation.x = x;
            assert_eq!(world.require::<WorldPose>(child).0.translation.x, 11.0);
            world.propagate();
            assert_eq!(world.require::<WorldPose>(child).0.translation.x, x);
            world.set_parent(child, Some(parent)).unwrap();
            world.propagate();
            assert_eq!(world.require::<WorldPose>(child).0.translation.x, 10.0 + x);
        });
        sim.step(2);
        sim.rebuild_derived();
        sim.restore(&checkpoint).unwrap();
        assert_eq!(sim.world().require::<WorldPose>(child).0.translation.x, 11.0);
    }
    sim.step(1);
}

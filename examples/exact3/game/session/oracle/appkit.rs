// Exercise the AppKit example through its safe scene functions in process.
// Keep native window management and the raw pointer ABI outside this probe.
fn main() {
    let mut scene = start(17).unwrap();
    assert!(scene.record_shader_selections().is_err());
    let mut picture = ScenePicture {
        tick: 0,
        x: 0,
        coins: 0,
    };
    assert!(scene_focus(&mut scene, true));
    assert!(!scene_key(&mut scene, 42, true));
    assert!(scene_key(&mut scene, 124, true));
    assert!(scene_key(&mut scene, 49, true));
    let mut trace = Vec::new();
    for at in [0, 17_000_000, 34_000_000, 51_000_000] {
        if at == 34_000_000 {
            assert!(scene_key(&mut scene, 49, false));
            assert!(scene_key(&mut scene, 124, false));
        }
        let count = scene_advance(&mut scene, at);
        assert!(count >= 0 && scene_present(&mut scene, &mut picture));
        trace.push((count, picture.tick, picture.x, picture.coins));
    }
    assert!(scene_focus(&mut scene, false));
    assert_eq!(picture.coins, 1);
    assert!(trace[1].2 > trace[0].2);
    use exact_game_session::{supported_encodings, GamepadAxis, Pad};
    assert_eq!(supported_encodings(Default::default()).bits(), 1);
    let mut controller = start(19).unwrap();
    let axis = Pad::standard_axis(GamepadAxis::LeftY, 0.5);
    assert_eq!(axis, Pad::Axis(GamepadAxis::LeftY, -0.5));
    controller.host_pad(3, axis).unwrap();
    controller.host_pad(3, Pad::Joined(Player(0))).unwrap();
    controller.host_pad(3, Pad::Left).unwrap();
    controller.host_pad(3, Pad::Left).unwrap();
    let error = String::from(controller.pixels([-1., 1.], 1.).unwrap_err());
    assert!(error.starts_with("E0106"));
    println!("scene {trace:?}, controller and invalid-size checks passed");
}

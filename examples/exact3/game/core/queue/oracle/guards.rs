use exact_game_core::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

struct Empty;
impl Game for Empty {
    type Args = ();
    fn registration() -> Registration {
        Registration::new()
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn main() {
    // The detach loop from input_recording.rs, with repeated calls and a busy owner.
    std::panic::set_hook(Box::new(|_| {}));
    let mut sim = Sim::new::<Empty>((), 0, Identity::default()).unwrap();
    let mut original = sim.record_inputs();
    sim.input(InputEvent {
        at: Tick(0),
        player: Player(0),
        kind: InputKind::Pressed("jump".into()),
    })
    .unwrap();
    let held = sim.checkpoint();
    for _ in 0..8 {
        print!("{} ", original.is_attached());
        original.detach();
        original.detach();
        let other = sim.record_inputs();
        let busy = catch_unwind(AssertUnwindSafe(|| original.attach())).is_err();
        print!("{} {} ", original.is_attached(), busy);
        drop(other);
        original.attach();
        original.attach();
        println!(
            "{} {}",
            original.is_attached(),
            sim.inputs_queued(0).unwrap().len()
        );
    }
    sim.restore(&held).unwrap();
    original.detach();
    let _next = sim.record_inputs();
    drop(original);
    println!(
        "{}",
        matches!(sim.restore(&held), Err(Refused::RestoreOtherRecording))
    );
}

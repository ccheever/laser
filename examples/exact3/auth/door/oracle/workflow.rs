// The test support owns temporary files and a loopback provider. Keep
// only state and public outcomes. Never serialize a random identity.
use crate::support::{other, Host, World};
use exact_auth_door::Phase;
fn observe(step: &str, h: &Host<'_>) {
    let phase = match h.door.phase() {
        Phase::Outside => 0,
        Phase::Starting => 1,
        Phase::Inside => 2,
        Phase::Closing => 3,
        Phase::Failed => 4,
    };
    println!(
        "view\t{step}\t{phase}\t{}\t{}\t{}\t{}\t{}\t{}",
        h.door.partition().is_some(),
        h.door.settled(),
        h.door.read_landed(),
        h.door.generation(),
        h.steps,
        h.held.len()
    );
}
pub fn cases() {
    let world = World::new();
    let mut h = world.launch();
    h.settle();
    observe("cold", &h);
    h.failing = 1;
    h.press("sign-in");
    observe("retry", &h);
    h.hold = true;
    h.press("sign-in");
    observe("inside", &h);
    let work = h.held.pop().unwrap();
    let c = work.capability();
    other(&world).sign_out().unwrap();
    h.settle_local();
    observe("retired", &h);
    let issued = c.generation();
    let current = h.door.generation();
    let held = h.door.dispatch(&work, |_| ()).is_ok();
    println!("dispatch\t{issued}\t{current}\t{held}");
}

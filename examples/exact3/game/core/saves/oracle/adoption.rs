// One saved game and three candidate games. A changed rate fails after
// successful inspection and registration, before a candidate can escape.
use exact_game_core::{Game, Identity, Input, Registration, Sim, World};
const OLD: Identity = Identity {
    logic: 1,
    content: 7,
};
const NEW: Identity = Identity {
    logic: 2,
    content: 7,
};
struct Case<const HZ: u32, const CONTINUE: bool>;
impl<const HZ: u32, const CONTINUE: bool> Game for Case<HZ, CONTINUE> {
    type Args = ();
    fn registration() -> Registration {
        let reg = Registration::new().hz(HZ);
        if CONTINUE {
            reg.continues(NEW, OLD, vec![])
        } else {
            reg
        }
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}
fn adopt<G: Game>(bytes: &[u8], id: Identity) {
    match Sim::adopt_save::<G>(bytes, id, None) {
        Ok((sim, outcome)) => println!(
            "{} {:?} {:?} {}",
            outcome.as_str(),
            outcome.report(),
            outcome.refusal(),
            sim.hash()
        ),
        Err(e) => println!(
            "refused {:?} {} {}",
            e.saved_identity, e.identity_changed, e
        ),
    }
}
fn main() {
    let bytes = Sim::new::<Case<60, false>>((), 42, OLD).unwrap().save();
    adopt::<Case<60, false>>(&bytes, OLD);
    adopt::<Case<60, false>>(&bytes, NEW);
    adopt::<Case<60, true>>(&bytes, NEW);
    adopt::<Case<30, true>>(&bytes, NEW);
    adopt::<Case<30, false>>(&bytes, OLD);
    adopt::<Case<60, true>>(&bytes[..12], NEW);
}

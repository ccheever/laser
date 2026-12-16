// This command is the same on the original model and the padded K session.
use exact_model::{fixtures::Fixture, Command, DoorSubject};
fn main() {
    let mut m = Fixture::Counter.model();
    println!("{:?}", m.step(Command::Drain));
}

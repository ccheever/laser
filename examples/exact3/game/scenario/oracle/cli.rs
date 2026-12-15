use exact_game_core::{Game,Input,Registration,World,Identity};
use exact_game_scenario::*;
struct Clock;
impl Game for Clock {
    type Args=();
    fn registration()->Registration{Registration::new()}
    fn setup(_: &mut World,_:&()){}
    fn tick(_: &mut World,_:&Input,_:&()){}
}
fn main()->std::process::ExitCode {
    drive_program::<Clock>(||Scenario::new("cli",Start::new(&(),5,Identity::default()))
        .step(Step::advance(3)).expect(Expect::pin(Pin::default()))
        .step(Step::advance(4)).expect(Expect::pin(Pin::default())))
}

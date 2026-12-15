// Same public API probe against the unmodified and overlaid crates.
use exact_game_core::{Tick, Identity, InputKind, Player};
use exact_game_scenario::{FeedbackChannel::*, FeedbackCoverage, Scenario, Start, Step, RollbackInput};
fn main() {
    let mut log=FeedbackCoverage::<u64>::default();
    log.record_event_for(1,Tick(0),"jump");
    log.record_response_for(1,Tick(0),AudioCue);
    println!("{log:?}");
    println!("{log:#?}");
    let mut log=FeedbackCoverage::<u64>::default();
    println!("{log:?}");
    log.record_event_for(9,Tick(4),"unanswered\n😀");
    log.record_response_for(7,Tick(50),HudDelta);
    log.record_response_for(2,Tick(5),CameraDelta);
    log.record_response_for(7,Tick(0),LookDelta);
    log.record_response_for(7,Tick(0),LookDelta);
    log.record_event_for(7,Tick(0),"quote \" and \\");
    println!("{log:?}\n{log:#?}");
    println!("{:?}",log.clone().report(u64::MAX));
    let drive=Scenario::new("wrap", Start::new(&(), 1, Identity::default()))
        .step(Step::advance(u64::MAX))
        .step(Step::rollback_with(2,vec![RollbackInput::new(1,Player(0),InputKind::Pressed("a".into()))]))
        .drive().unwrap();
    println!("rollback {:?}",drive.inputs.iter().map(|v|v.enqueue.0).collect::<Vec<_>>());
}

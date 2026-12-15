// The concurrent worker test may publish both events in one revision.
// Exercise the retained-token comparison independently of scheduling.
use exact_engine_api::{reply_authority::ReplyEpoch, ArmedDeadline, Deadline};
use exact_apple_inputs::captured::exact_armed_deadline_same;
fn main() {
    let mut epoch=ReplyEpoch::default();
    let time=Deadline{at_ms:12., now_ms:1., tolerance_ms:0.5};
    let first=ArmedDeadline{time,construction:epoch.construction(7),owner:19};
    let mut later=first;
    later.time.now_ms=4.;
    let mut generation=first;
    generation.construction.generation+=1;
    let mut foreign=first;
    foreign.construction.session=8;
    epoch.rotate();
    let rotated=ArmedDeadline{construction:epoch.construction(7),..first};
    let other=ArmedDeadline{owner:20,..first};
    for arm in [first,later,foreign,generation,rotated,other] {
        println!("{}",unsafe{exact_armed_deadline_same(&first,&arm)});
    }
}

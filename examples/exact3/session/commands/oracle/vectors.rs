use exact_engine_api::{ArmedDeadline, Cause, ClockFiring, Deadline, Event, Turn, Verdict, reply_authority::ReplyEpoch};
use exact_session::cli;
use serde_json::json;

fn turn(kind:u32,v:Verdict,ms:f64)->Turn {
    let cause=match kind {
        2=>Cause::ClockFired(Box::new(ClockFiring{
            arm:ArmedDeadline{time:Deadline{at_ms:ms,now_ms:0.,tolerance_ms:0.},
                construction:ReplyEpoch::default().construction(1),owner:0},
            now_ms:ms,step:None,live:None,arrival:None})),
        1=>Cause::Event(Event::Clock{by_ms:Some(ms)}),
        3=>Cause::Event(Event::Clock{by_ms:None}),
        _=>Cause::Event(Event::Back)
    };
    Turn{index:0,cause,verdict:v,reads:vec![],writes:vec![],released:vec![],cancelled:vec![],url:String::new(),arrival:None}
}

include!("choices.rs");
fn main(){
    choices();
    let mut turns=vec![];
    for (kind,v,ms) in include!("walk.rs") {
        let before=cli::clock_time(&turns);
        turns.push(turn(kind,v,ms));
        let after=cli::clock_time(&turns);
        println!("{}",json!(["time",before,kind,v as u32,ms,after]));
    }
}

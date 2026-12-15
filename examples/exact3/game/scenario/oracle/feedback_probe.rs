// Same public API probe against the unmodified and overlaid crates.
use exact_game_core::{Tick, Identity, InputKind, Player};
use exact_game_scenario::{FeedbackChannel::*, FeedbackCoverage, Scenario, Start, Step, RollbackInput};
fn main() {
    if std::env::args().nth(1).as_deref()==Some("scale"){
        for n in [16_000,64_000]{scale(n);}
        return
    }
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

use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};
static COMPARISONS:AtomicUsize=AtomicUsize::new(0);
#[derive(Debug,Clone,PartialEq,Eq)]
struct Key(usize);
impl Ord for Key {
    fn cmp(&self,b:&Self)->std::cmp::Ordering {
        COMPARISONS.fetch_add(1,Relaxed);
        self.0.cmp(&b.0)
    }
}
impl PartialOrd for Key {
    fn partial_cmp(&self,b:&Self)->Option<std::cmp::Ordering>{Some(self.cmp(b))}
}

fn scale(n:usize) {
    let mut log=FeedbackCoverage::<Key>::default();
    COMPARISONS.store(0,Relaxed);
    let start=std::time::Instant::now();
    for i in 0..n {
        log.record_event_for(Key(i),Tick(i as u64),"jump");
        log.record_response_for(Key(i),Tick(i as u64),AudioCue);
    }
    let record_ns=start.elapsed().as_nanos();
    let look=std::time::Instant::now();
    let rows=log.report(0);
    let report_ns=look.elapsed().as_nanos();
    let comparisons=COMPARISONS.load(Relaxed);
    assert_eq!(rows.len(),n);
    for (i,row) in rows.iter().enumerate(){
        assert_eq!(row.cause,Key(i));
        assert_eq!(row.tick,Tick(i as u64));
        assert_eq!(row.event,"jump");
        assert_eq!(row.answered_by,[AudioCue]);
    }
    // Count work instead of asserting a time on a shared host.
    assert!(comparisons>0 && comparisons<=8*n*(n.ilog2() as usize+1),"{n}: {comparisons}");
    println!("{} {} {} {} {}",n,rows.len(),comparisons,record_ns,report_ns);
}

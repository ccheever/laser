// Same public API probe against the unmodified and overlaid crates.
use exact_game_core::{Tick, Identity, InputKind, Player};
use exact_game_scenario::{FeedbackChannel::*, FeedbackCoverage, Scenario, Start, Step, RollbackInput};
struct Empty;
impl exact_game_core::Game for Empty {
    type Args=();
    fn registration()->exact_game_core::Registration {exact_game_core::Registration::new()}
    fn setup(_: &mut exact_game_core::World,_:&()){}
    fn tick(_: &mut exact_game_core::World,_:&exact_game_core::Input,_:&()){}
}

fn check_runner(){
    use exact_game_scenario::{ViewStart,PlayerStart};
    let mut bindings=exact_game_input::Bindings::new();
    bindings.bind_action(Player(1),"open","KeyF").unwrap();
    bindings.bind_action(Player(2),"jump","WheelDown").unwrap();
    let player=PlayerStart::from_bindings(Player(1),&bindings);
    println!("bound {:?}",player.actions);
    let view=ViewStart::new(27,100.,60.,1.)
        .anchor("boundary é",[1.,2.,3.,4.]).anchor("second",[5.,6.,7.,8.]);
    let start=Start::new(&(),42,Identity::default()).view(view)
        .player(PlayerStart::new(Player(1),&["other"]))
        .player(PlayerStart::new(Player(2),&["unrelated"])).player(player);
    let report=Scenario::new("anchor",start).step(Step::press(Player(1),"open"))
        .step(Step::save_load()).step(Step::advance(2)).run::<Empty>();
    assert!(report.passed(),"{report}");
    println!("{report}");
}
fn main() {
    if std::env::args().nth(1).as_deref()==Some("scale"){
        for n in [16_000,64_000]{scale(n);}
        return
    }
    check_runner();
    if std::env::args().nth(1).as_deref()==Some("geometry"){std::panic::set_hook(Box::new(|_|{}));generated_runner();return}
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

fn generated_runner(){
    use exact_game_scenario::{ViewStart,PlayerStart};
    // Distribute each special value over every screen and anchor coordinate.
    let values=[0f32,-0.,f32::INFINITY,f32::NEG_INFINITY,f32::from_bits(0x7fc00123),
                f32::from_bits(1),1.,2.,100.];
    for at in 0..11 {
        for x in values {
            let mut v=[80.,40.,1.,0.,0.,0.,0.,0.,0.,1.,1.];
            v[at]=x;
            let view=ViewStart::new(8,v[0],v[1],v[2])
                .safe_area(v[3],v[4],v[5],v[6]).anchor("slot",[v[7],v[8],v[9],v[10]]);
            let start=Start::new(&(),17,Identity::default()).view(view)
                .player(PlayerStart::new(Player(1),&["alpha"]))
                .player(PlayerStart::new(Player(2),&["beta"]))
                .player(PlayerStart::new(Player(1),&["second"]));
            let s=Scenario::new("geometry",start).step(Step::hold(Player(1),"second",1));
            let r=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||s.run::<Empty>()));
            match r { Ok(r)=>println!("{at} {:08x} {r}",x.to_bits()),Err(e)=>{
                let why=e.downcast_ref::<String>().map(String::as_str).or_else(||e.downcast_ref::<&str>().copied());
                println!("{at} {:08x} panic {why:?}",x.to_bits())
            } }
        }
    }
}

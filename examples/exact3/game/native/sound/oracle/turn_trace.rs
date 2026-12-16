mod common;
use common::*;
use exact_game_native_sound::{Count,Event};
use std::fmt::Write;
use std::time::Duration;

#[test]
fn turns_generated() -> Check {
    let mut world=world()?;
    let (recorder,counts)=heard(&mut world,Some(stereo(48000)),false,None);
    let mut now=Duration::from_secs(1);
    let mut paced=Paced::new(vec![],&recorder,48000,1.0);
    let mut state=127u32;
    let mut trace=String::new();
    for i in 0..1024 {
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        recorder.tape().deferred=state&32!=0;
        if state%19==0 {
            let rate=if state&128==0{44100}else{48000};
            recorder.lose((state%7!=0).then_some(stereo(rate)));
            paced.per_second=rate as f64;
        }
        if state%3==0{recorder.complete()}
        turns(&mut world,&mut paced,&mut now,1,state&256==0)?;
        writeln!(trace,"{i} {state} {:?} {:?} {} {} {} {} {}",
            counts.format(),counts.callbacks(),counts.event(Event::Refused),
            counts.event(Event::Reopened),counts.event(Event::Silenced),
            counts.player(Count::Ticks),counts.player(Count::Digest)).unwrap();
    }
    std::fs::write(concat!(env!("PORT"),"/turns.trace"),trace).unwrap();
    Ok(())
}

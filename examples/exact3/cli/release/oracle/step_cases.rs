#![allow(dead_code)]
use exact_apple_stamp::{StepEvent,StepPhase};
use std::{io::{self,Write},hint::black_box};
use serde_json::json;
mod k { include!(env!("XCLI_BINDINGS")); }
mod stock { use super::*; include!("original_step.rs"); }
mod typed { use super::*; include!("step.rs"); }
#[derive(Default,PartialEq,Debug)]
struct Log { bytes: Vec<u8>, flushes: usize, fail: bool }
impl Write for Log {
    fn write(&mut self, all: &[u8]) -> io::Result<usize> {
        if self.fail { return Err(io::Error::other("write")); }
        self.bytes.extend_from_slice(all);
        Ok(all.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        self.flushes+=1;
        if self.fail { return Err(io::Error::other("flush")); }
        Ok(())
    }
}
fn main() {
    let mut cases = vec![StepEvent::start("fetch-host"),StepEvent::done("fetch-host","reused",11),StepEvent::done("fetch-host","rebuilt",12)];
    for i in 0..48 {
        cases.push(StepEvent {
            event: if i%3==0 {"other\n\""} else {"build.step"},
            step: match i/8 {
                0=>String::new(),1=>"write \u{1b}\n\t\r".into(),
                2=>"é 💡 漢字".into(),3=>"\\\"\u{0000}\u{0008}\u{000c}".into(),
                4=>"x".repeat(513),_=>"\u{2028}\u{2029} /".into(),
            },
            phase: if i&1==0 {StepPhase::Start} else {StepPhase::Done},
            status: (i&2!=0).then_some(if i%3==0 {"a\"\n"} else if i%3==1 {""} else {"done"}),
            elapsed_ms: (i&4!=0).then_some([0,1,11,1000000,u64::MAX,1<<63][i/8]),
        });
    }
    if let Some(arm)=std::env::args().nth(1) {
        let mut log=Log::default();
        let start=std::time::Instant::now();
        for _ in 0..256 {
            for e in &cases {
                log.bytes.clear();
                if arm=="adapter" { typed::emit_line(black_box(e),&mut log) }
                else { stock::emit_line(black_box(e),&mut log) }
                black_box(&log);
            }
        }
        println!("{} {}",start.elapsed().as_nanos(),log.flushes);
        return
    }
    for e in &cases {
        for fail in [false,true] {
            let mut a=Log{fail,..Default::default()};
            let mut b=Log{fail,..Default::default()};
            stock::emit_line(e,&mut a);
            typed::emit_line(e,&mut b);
            assert_eq!(a,b);
            assert_eq!(b.flushes,1);
            if !fail {
                println!("{}",json!([e.event,e.step,e.status,matches!(e.phase,StepPhase::Done),
                    e.elapsed_ms.map(|v|v.to_string()),String::from_utf8(a.bytes).unwrap()]))
            }
        }
    }
}

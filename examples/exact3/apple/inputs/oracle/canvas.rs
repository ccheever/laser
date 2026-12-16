// The entry module is compiled unchanged in the reference executable.
// Only Session completions are scripted. Use the real event, formatter,
// target, deadline, stamp and verdict types from the pinned dependencies.
extern crate self as exact_apple_session;
use exact_engine_api::{Verdict,Deadline,Event,ArmedDeadline,reply_authority::ReplyEpoch};
use std::{ffi::c_void,collections::VecDeque};
mod captured { pub type Now=unsafe extern "C" fn()->f64; }
#[cfg(mixed)] mod bindings {include!("canvas_k.rs");}
#[cfg(mixed)] use bindings::ffi as k;
#[cfg(mixed)] mod fixture {include!("canvas_json.rs");}
#[cfg(mixed)] use fixture::ffi as json_k;
#[cfg(mixed)] mod session_k {include!("session_adapter.rs");}
#[cfg(mixed)] #[path="adapted.rs"] mod entries;
#[cfg(not(mixed))] #[path="original.rs"] mod entries;
use entries::*;

#[derive(Debug)]
struct Host {
    turn:u64, recorded:bool, arm:Option<ArmedDeadline>, status:Verdict,
    turns:VecDeque<Verdict>, log:Vec<String>,
}
impl Host {
    fn scroll_quiet_interval(&mut self,node:u32)->Option<(f64,f64)>{
        self.log.push(format!("quiet {node}"));
        self.arm.map(|a|(a.time.at_ms,a.time.tolerance_ms))
    }
    fn set_scroll_interactive(&mut self,v:bool){self.log.push(format!("active {v}"))}
    fn take_renewed_views(&mut self)->Vec<u32>{
        self.log.push("take".into());
        if self.recorded {vec![0,1,u32::MAX,1]} else {vec![]}
    }
    fn live_clock(&mut self,read:Box<dyn Fn()->f64>)->Verdict {
        self.log.push(format!("read {}",read().to_bits()));
        self.status
    }
    fn deadline(&self)->Option<Deadline>{self.arm.map(|a|a.time)}
    fn armed_deadline(&self)->Option<ArmedDeadline>{self.arm}
    fn post_deadline(&mut self,t:ArmedDeadline,v:f64)->Verdict{
        self.log.push(format!("post {} {}",t.owner,v.to_bits()));self.status
    }
    fn next_turn_index(&self)->u64{self.turn}
}
struct Loaded {engine:Host}
impl Loaded {
    fn run(&mut self)->Verdict {
        let e=&mut self.engine;
        if e.recorded {e.turn+=1}
        let v=e.turns.pop_front().unwrap_or(Verdict::Idle);
        e.log.push(format!("run {v:?}"));
        v
    }
}
pub struct Session {loaded:Loaded,fail:usize,access:usize,post:bool,run:bool}
impl Session {
    fn engine(&mut self)->Result<&mut Loaded,String>{
        self.access+=1;
        if self.fail==0 || self.fail==self.access {Err("unavailable".into())}
        else {Ok(&mut self.loaded)}
    }
    fn record(&mut self,r:Result<(),String>)->bool{
        self.loaded.engine.log.push(format!("record {r:?}")); r.is_ok()
    }
    fn post(&mut self,event:Event)->bool{
        self.loaded.engine.log.push(match event {
            Event::Observed{record,value}=>format!("event {record:?} {value:?}"),
            Event::Clock{by_ms}=>format!("clock {:?}",by_ms.map(f64::to_bits)),
            _=>unreachable!(),
        });
        self.post
    }
    fn settler(&self)->impl Fn(&mut Loaded){|e|e.engine.log.push("settle".into())}
}
pub unsafe fn exact_session_run(raw:*mut c_void)->bool{
    let s=&mut *raw.cast::<Session>();
    s.loaded.engine.log.push("session run".into());
    s.run
}
extern "C" fn visit(ctx:*mut c_void,id:u32){unsafe{(*ctx.cast::<Vec<u32>>()).push(id)}}
unsafe extern "C" fn clock()->f64{-0.0}
#[cfg(mixed)]
fn skip(name:&str)->bool {std::env::args().nth(1).as_deref()==Some(name)}
fn main(){
    let special=[-0.,0.,f64::INFINITY,f64::NEG_INFINITY,f64::NAN,f64::from_bits(1),f64::MAX,-f64::MAX,-9.,1.,200.];
    let mut epoch=ReplyEpoch::default();
    let target=exact_scene::Target{revision:u64::MAX,node:73,generation:15};
    let trace=std::env::args().nth(1).is_some();
    for i in 0..if trace {96} else {4096+Verdict::ALL.len()*4} {
        let [x,y,z]=[i,i/11,i/121].map(|a|special[a%special.len()]);
        let time=Deadline{at_ms:x,tolerance_ms:y,now_ms:y};
        let token=ArmedDeadline{time,construction:epoch.construction(11),owner:i as u64};
        let status=if i>=4096 {Verdict::Queued} else {Verdict::ALL[i%Verdict::ALL.len()]};
        let first=if i%3==0 {Verdict::Idle} else {Verdict::ALL[(i/3)%Verdict::ALL.len()]};
        let reply=Verdict::ALL[(i/22)%Verdict::ALL.len()];
        let host=Host{turn:0,recorded:i%4<2,arm:(i%7!=2).then_some(token),status,
            turns:[first,Verdict::Idle,reply].into(),log:vec![]};
        let mut host=host;
        if i>=4096 {
            let v=Verdict::ALL[(i-4096)/4];
            host.turns=if i%2==0 {[Verdict::Accepted,Verdict::Idle,v].into()} else {[Verdict::Idle,v].into()};
        }
        let mut s=Session{loaded:Loaded{engine:host},fail:if i<4096 && i%13<4 {i%13} else {usize::MAX},
                          access:0,post:i%5!=1,run:i%5!=2};
        let raw=(&mut s as *mut Session).cast();
        let (mut lo,mut hi,mut at,mut late)=(5.,6.,7.,8.);
        let mut ids=Vec::<u32>::new();
        unsafe {
            let posted=exact_session_scrolled(raw,9,17,&target,x,y,i%2==0);
            let quiet=exact_session_scroll_quiet(raw,13,&mut lo,&mut hi);
            exact_session_scroll_interactive(raw,i%2==1);
            exact_session_take_renewed(raw,(&mut ids as *mut Vec<u32>).cast(),visit);
            let live=exact_session_live_clock(raw,clock);
            s.access=0;
            #[cfg(not(exact_canvas_seek))]
            let wake=(exact_session_deadline(raw,z,&mut at,&mut late),exact_session_wake(raw,z));
            #[cfg(exact_canvas_seek)]
            let wake={
                let mut p=std::ptr::null_mut();
                let armed=exact_canvas_deadline(raw,z,&mut at,&mut late,&mut p);
                if armed {let boxed=Box::from_raw(p);assert_eq!(boxed.owner,token.owner);assert_eq!(boxed.construction,token.construction)}
                else {assert!(p.is_null())}
                let mut ran=true;
                s.access=0;
                (armed,exact_canvas_wake(raw,&token,z,&mut ran),ran)
            };
            println!("{i} {posted} {quiet} {ids:?} {live} {wake:?} {:?} {} {:?}",
                [lo,hi,at,late].map(f64::to_bits),s.access,s.loaded.engine.log);
        }
    }
}

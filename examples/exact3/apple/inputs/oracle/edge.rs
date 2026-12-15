#![allow(private_interfaces,private_bounds,dead_code)]
// Compile private Rust bodies in isolation with deterministic completion
// sources. No K output is available to this executable.
use std::{collections::{VecDeque,BTreeMap,BTreeSet}, ffi::c_void};
include!("private.rs");

trait Engine: Sized {
    fn next_turn_index(&self) -> u64;
    fn run(&mut self) -> Verdict;
}
trait Deadlines {
    fn post_deadline(&mut self, _: ArmedDeadline, _: f64) -> Verdict;
}
type ArmedDeadline=u64;
struct SessionLoader<E> {engine:E, settles:usize}
impl<E: Engine> Engine for SessionLoader<E> {
    fn next_turn_index(&self)->u64 {self.engine.next_turn_index()}
    fn run(&mut self)->Verdict {self.engine.run()}
}
struct Session<E> {loaded:SessionLoader<E>,record:u32}
impl<E> Session<E> {
    fn engine(&mut self)->Result<&mut SessionLoader<E>,String>{Ok(&mut self.loaded)}
    fn settler(&self)->fn(&mut SessionLoader<E>){|s| s.settles+=1}
    fn record(&mut self,r:Result<(),String>)->bool{
        self.record=if r.is_ok(){1}else{0};
        r.is_ok()
    }
}
struct Probe { post:Verdict, run:Verdict, calls:u64, advances:bool }
impl Engine for Probe {
    fn next_turn_index(&self)->u64 {if self.advances {self.calls} else {0}}
    fn run(&mut self)->Verdict {
        self.calls+=1;
        if self.calls>1 {Verdict::Idle} else {self.run}
    }
}
impl Deadlines for Probe {
    fn post_deadline(&mut self,_:u64,_:f64)->Verdict{self.post}
}
fn probe(post:Verdict,run:Verdict,advances:bool)->Session<Probe>{
    Session{loaded:SessionLoader{engine:Probe{post,run,calls:0,advances},settles:0},record:2}
}

extern "C" fn receive(p:*mut c_void,id:u32,modal:bool) {
    unsafe {(*p.cast::<Vec<(u32,bool)>>()).push((id,modal))};
}
struct DialogCommand {target:u32,action:DialogAction}
fn main(){
    worker_cases();
    for &v in Verdict::ALL {
        let mut s=probe(v,v,true);
        let mut ran=false;
        let result=drain(&mut s,&mut ran);
        let code=if result.is_err(){0}else if s.loaded.engine.calls>1{3}else{4};
        println!("drain {} {code} {} {}",v as u32,ran,s.loaded.settles);
        for posting in [true,false] {
            let mut s=probe(if posting {v} else {Verdict::Queued},v,true);
            let mut ran=false;
            let ok=run_wake(&mut s,1,0.,&mut ran);
            println!("wake {} {posting} {} {ok} {ran} {}",v as u32,s.record,s.loaded.settles);
        }
        for advances in [false,true] {
            let mut s=probe(v,v,advances);
            let (_,recorded)=run_captured(&mut s,Engine::run).unwrap();
            println!("turn {} {} {}",s.loaded.engine.next_turn_index(),recorded,s.loaded.settles);
        }
    }
    for first in 0..5 {
        for second in 0..5 {
            let commands=[first,second].iter().enumerate().map(|(i,&tag)|DialogCommand{
                target:i as u32, action: match tag {0=>DialogAction::Show,1=>DialogAction::Hide,
                    2=>DialogAction::Toggle,3=>DialogAction::ShowModal,_=>DialogAction::Close}
            }).collect();
            let mut result=Vec::<(u32,bool)>::new();
            let ok=deliver_dialog_commands(commands,std::ptr::from_mut(&mut result).cast(),receive).is_ok();
            let mut output=[7,7];
            for (i,modal) in result {output[i as usize]=modal as u8;}
            println!("dialog {first} {second} {ok} {} {}",output[0],output[1]);
        }
    }
}

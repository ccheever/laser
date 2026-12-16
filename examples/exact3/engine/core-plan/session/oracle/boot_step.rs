use std::cell::Cell;
use std::collections::{BTreeMap,BTreeSet};
use exact_plan::{Opcode,SlotsId};

struct Row { body:usize }
struct Plan {
    derives:[Row;2], router:Option<SlotsId>, flags:u64, refuse:u64, log:Cell<u64>
}
impl Plan {
    fn code(&self,body:usize)->&[u8]{
        if body==0 {&[]} else {&[6,1,0,0,0]}
    }
    fn event(&self,code:u64)->Result<(),u64>{
        self.log.set(self.log.get()*16+code);
        if self.refuse==code {return Err(code);}
        Ok(())
    }
}
struct Slot{value:u64}
struct Graph{slots:[Slot;2]}
struct State{route_guards:Vec<usize>,graph:Graph}
struct Kept;
struct Seed{carry:(),report:Report}
struct Report{carried_resources:u64}
impl Kept {
    fn match_resource(&self,p:&Plan,id:usize,_:&())->Option<u64>{
        p.event(6+id as u64).unwrap();
        (p.flags&16!=0).then_some(10+id as u64)
    }
}
mod terminal_reload {
    use super::*;
    pub(super) fn match_carried_resource(_:(),p:&Plan,id:usize,_:&())->Option<u64>{
        p.event(8+id as u64).unwrap();
        (p.flags&32!=0).then_some(20+id as u64)
    }
}
mod exact_core_data {
    pub enum Question { Ask{args:()}, Skip }
    pub(super) fn cell(_:&super::Plan,id:usize,_:exact_core_eval::ResourcePart)->usize{id}
}
type Questions=BTreeMap<usize,exact_core_data::Question>;
mod data {
    use super::*;
    pub(super) fn boot_question<const SELECT:u32>(p:&Plan,_:&mut State,_:&(),q:&mut Questions,id:usize)->Result<(),u64>{
        p.event(3+id as u64)?;
        q.insert(id,if p.flags&(64<<id)!=0{exact_core_data::Question::Ask{args:()}}else{exact_core_data::Question::Skip});
        Ok(())
    }
}
mod guards {
    use super::*;
    pub(super) fn guard_resources_set(g:&[usize])->BTreeSet<usize>{g.iter().copied().collect()}
    pub(super) fn hold_slot(_:&[usize])->Option<SlotsId>{None}
    pub(super) fn enforce_boot<const DATA:bool>(p:&Plan,_:&mut State)->Result<(),u64>{p.event(5)}
}
fn eval_root_derive(id:usize,p:&Plan,_:&mut (),_:&mut State,_:&(),_:&Questions,_:&mut ())->Result<(),u64>{
    p.event(1+id as u64)
}
include!("original_boot_step.rs");

pub fn cases(){
    for flags in 0u64..256{
        let label=format!("boot_step_{}",flags/16);
        for refuse in 0u64..=5{
            let p=Plan{derives:[Row{body:0},Row{body:1}],router:Some(SlotsId(1)),flags,refuse,log:Cell::new(0)};
            for mode in 0..=3 {
                if mode!=0 && flags%16>1 {continue;}
                let answer=match (flags&4!=0,mode==1) {
                    (true,true)=>original::<false,true>(&p,mode),
                    (false,true)=>original::<false,false>(&p,mode),
                    (true,false)=>original::<true,true>(&p,mode),
                    (false,false)=>original::<true,false>(&p,mode),
                };
                super::record(&label,196,"",&[],&[flags,refuse,mode],0,&answer);
            }
        }
    }
}

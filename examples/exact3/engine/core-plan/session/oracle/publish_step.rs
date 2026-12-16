use exact_core_plan::CONTROLS;
use std::cell::Cell;
#[derive(Clone,Copy)]
enum CoreFault {TypeMismatch,MalformedStyle,Other}
struct Plan {bits:u32,log:Cell<u64>}
impl Plan {
    fn has(&self,k:u32)->bool {self.bits&k!=0}
    fn hit(&self,k:u64){self.log.set(self.log.get()*16+k);}
    fn publish(&self)->Result<(),CoreFault>{
        match (self.bits>>4)&3 {0=>Ok(()),1=>Err(CoreFault::MalformedStyle),_=>Err(CoreFault::Other)}
    }
}
struct Forms;
impl Forms {
    fn publish(&self,p:&Plan,_:Option<()>,_:&mut (),_:(),_:(),v:&u64,j:&mut Vec<u64>,view:u32)->Result<(),CoreFault>{
        p.hit(1);j.push(*v);j.push(view.into());p.publish()
    }
}
struct Styles;
impl Styles {fn paint(&self)->Option<()>{None}}
struct Session {styles:Option<Styles>}
#[derive(Clone,Copy)]
struct Theme {themed:fn(&Plan,(),u64)->u64}
struct Links {theme:Option<Theme>,property_mask:u32}
impl Links {fn selected_columns<const SELECT:u32>(&self){}}
struct Mounted<'a>{names:&'a Plan}
mod field {
    use super::*;
    pub(super) fn publish<const SELECT:u32>(_:(),_:(),_:&mut (),names:&mut &Plan,_:(),value:Option<&u64>,journal:Option<&mut Vec<u64>>)->Result<(),CoreFault>{
        names.hit(3);journal.unwrap().push(value.copied().unwrap_or_default());names.publish()
    }
}
enum Destination {Property((),(),()),Style((),(),Forms,u32,())}
struct Binding {target:Destination,body:(),reads:Vec<()>}
#[derive(Default)]
struct Graph {kind:u64,view:u64}
impl Graph {
    fn subscribe(&mut self,b:Binding){
        assert_eq!(b.reads.len(),1);
        match b.target{Destination::Property(..)=>self.kind=4,Destination::Style(_,_,_,v,_)=>{self.kind=5;self.view=v.into();}}
    }
}
#[derive(Default)]
struct State {graph:Graph}
fn original(p:&Plan,index:usize,state:&mut State,journal:&mut Vec<u64>)->Result<(),CoreFault>{
    const SELECT:u32=0;
    let session=Session{styles:None};
    let mut mounted=Mounted{names:p};
    let mut journal=journal;
    let links=Links{
        theme:p.has(2).then_some(Theme{themed:|p,_,v|{p.hit(2);v+1}}),
        property_mask:if p.has(64){CONTROLS}else{0},
    };
    let (turn,site,field,body,binding)=(&mut (),(),(),(),());
    let forms=p.has(1).then_some(Forms);
    let value=p.has(4).then_some(11u64);
    let reads=vec![();usize::from(p.has(8))];
    include!("original_publish_step.rs");
    Ok(())
}
pub(super) fn cases(){
    for index in [0u32,1,123,65535,65536,u32::MAX-1] {
        for bits in 0u32..128 {
            let p=Plan{bits,log:Cell::new(0)};
            let mut state=State::default();
            let mut journal=Vec::new();
            let outcome=match original(&p,index as usize,&mut state,&mut journal){
                Ok(())=>0,Err(CoreFault::TypeMismatch)=>3,Err(CoreFault::MalformedStyle)=>1,Err(CoreFault::Other)=>2,
            };
            journal.resize(2,0);
            super::record(&format!("publish_step_{index}"),238,"",&[],&[index.into(),bits.into()],0,
                &[outcome,p.log.get(),state.graph.kind,state.graph.view,journal[0],journal[1]]);
        }
    }
}

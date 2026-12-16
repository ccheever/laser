use std::cell::Cell;
use exact_plan::{Opcode,SlotsId,DerivesId};
use exact_core_plan::PAGINATED;
include!("original_direct.rs");
struct Row {unsettled:bool,body:(),name:(),ty:()}
struct Plan {bits:u32,log:Cell<u64>,derives:Vec<Row>,slots:Vec<()>,scope:Cell<u64>}
impl Plan {
    fn has(&self,k:u32)->bool{self.bits&k!=0}
    fn hit(&self,k:u64){self.log.set(self.log.get()*16+k);}
    fn code(&self,_:())->&[u8]{if self.has(2){&[6,1,0,0,0,40]}else{&[6,1,0,0,0,39]}}
    fn str(&self,_:())->&str{"d"}
}
mod append {
    use super::*;
    pub(super) fn alias(p:&Plan,_:usize)->Option<SlotsId>{p.hit(2);p.has(8).then_some(SlotsId(6))}
    pub(super) fn lengths(p:&Plan,_:&[u8],_:&mut (),deriving:u32){p.hit(7);p.scope.set(deriving.into());}
}
enum Expr {Read(u32)}
enum Alias {Projection(u32),Slot(u32)}
struct Derived {slot:SlotsId,alias:Option<Alias>}
struct Core<'a>(&'a Plan);
impl Core<'_>{
    fn derive(&mut self,Expr::Read(n):Expr)->Result<u32,u32>{
        self.0.hit(5);
        if self.0.has(256){Err(5)}else{Ok(n+10)}
    }
}
enum Destination {Derive(SlotsId,(),DerivesId)}
struct Binding {target:Destination,body:(),reads:()}
struct Graph {slots:Vec<Source>,subscribed:bool}
struct Source {cell:Option<u32>}
impl Graph {
    fn source(&mut self,core:&mut Core<'_>,_:Value)->Result<u32,u32>{
        core.0.hit(11);
        if core.0.has(4096){Err(11)}else{Ok(7)}
    }
    fn subscribe(&mut self,b:Binding){
        let Destination::Derive(slot,_,id)=b.target;
        assert_eq!((slot.0,id.0),(7,0));
        self.subscribed=true;
    }
}
struct State {graph:Graph,derives:Vec<Option<Derived>>,order_members:bool}
struct Image<const DATA:bool>{deriving:u32,questions:Option<&'static ()>,journal:Vec<()>,reads:()}
impl<const DATA:bool> Image<DATA>{
    fn new(_:&State,_:&())->Self{Self{deriving:u32::MAX,questions:None,journal:vec![],reads:()}}
}
struct Value;
impl Value {
    fn conforms(&self,p:&Plan,_:())->bool{p.hit(9);!p.has(1024)}
    fn typed(&self,p:&Plan,_:())->bool{p.has(2048)}
}
fn evaluator<const DATA:bool>(_:&(),p:&Plan,image:&mut Image<DATA>)->Result<Value,u32>{
    p.hit(8);
    assert!(image.questions.is_some());
    p.scope.set(image.deriving.into());
    image.journal.push(());
    if p.has(512){Err(8)}else{Ok(Value)}
}
fn original<const DATA:bool,const SELECT:u32>(p:&Plan,state:&mut State,journal:&mut Vec<()>)->Result<(),String>{
    let changes=&();
    const questions:&()=&();
    let core=&mut Core(p);
    let index=0;
    let lower=|_:&[u8]|->Result<(),String>{
        p.hit(3);
        if p.has(128){Err("lower".into())}else{Ok(())}
    };
    include!("original_rootderive.rs")
}
pub(super) fn cases(){
    for bits in 0u32..8192 {
        if bits&1!=0 && bits>=64 {continue;}
        let p=Plan{bits,log:Cell::new(0),scope:Cell::new(1u64<<32),slots:vec![();2],
            derives:vec![Row{unsettled:bits&1!=0,body:(),name:(),ty:()}]};
        let graph=Graph{slots:(0..7).map(|id|Source{cell:(!p.has(64)).then_some(id)}).collect(),subscribed:false};
        let mut state=State{graph,derives:vec![None],order_members:p.has(32)};
        let mut journal=Vec::new();
        let reply=match (p.has(16),p.has(4)){
            (false,false)=>original::<false,0>(&p,&mut state,&mut journal),
            (false,true)=>original::<false,PAGINATED>(&p,&mut state,&mut journal),
            (true,false)=>original::<true,0>(&p,&mut state,&mut journal),
            (true,true)=>original::<true,PAGINATED>(&p,&mut state,&mut journal),
        };
        let status=match reply.as_ref().err().map(String::as_str){
            None=>0,Some("lower")=>3,Some("5")=>5,Some("derive d: 8")=>8,Some("11")=>11,
            Some("derive d violates its declared type")=>15,
            Some(s) if s.ends_with("holds a number that is not finite")=>16,
            Some("root derive reads an owned slot")=>17,_=>panic!("{reply:?}"),
        };
        let (slot,alias)=match state.derives.pop().unwrap(){
            None=>(0,0),Some(d)=>(d.slot.0,match d.alias{Some(Alias::Slot(v))=>v,Some(Alias::Projection(v))=>100+v,None=>0}),
        };
        super::record_bytes(&format!("rootderive_step_{}",bits/512),245,p.code(()),&[],&[bits.into()],0,
            &[status,p.log.get(),slot.into(),alias.into(),p.scope.get(),journal.len() as u64,state.graph.subscribed.into()]);
    }
}

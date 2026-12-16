use std::cell::Cell;

#[derive(Clone,Copy,PartialEq)]
struct SlotsId(u32);
struct Row { name:u32,ty:u32,owner:Option<()>,late:bool,init:usize }
struct Plan { slots:Vec<Row>,router:Option<SlotsId>,mask:u64,log:Cell<u64> }
impl Plan {
    fn code(&self,_:usize)->u64 {self.note(6);self.mask}
    fn note(&self,n:u64){self.log.set(self.log.get()*16+n);}
    fn str(&self,_:u32)->&str {"cell"}
}
#[derive(Clone,Copy)]
enum Value { Unit, Live(u64) }
impl Value {
    fn id(self)->u64 {if let Value::Live(id)=self {id}else{1}}
    fn conforms(&self,p:&Plan,_:u32)->bool {p.note(9);p.mask&2048==0}
    fn typed(&self,p:&Plan,_:u32)->bool {p.mask&4096!=0}
}
struct Source { cell:Option<()>,value:Value }
struct Graph { slots:Vec<Source> }
impl Graph {
    fn source(&mut self,core:&Plan,value:Value)->Result<(),&'static str>{
        core.note(11);
        if core.mask&8192!=0{return Err("full");}
        self.slots.push(Source{cell:Some(()),value});
        Ok(())
    }
}
struct State { graph:Graph }
struct Image<const DATA:bool>{questions:Option<&'static ()>,journal:Vec<u32>}
impl<const DATA:bool> Image<DATA>{
    fn new(_:&State,_:&())->Self{Self{questions:None,journal:vec![]}}
}
fn restored_setting(p:&Plan,_:&State,_:usize)->Option<Value> {
    p.note(5);(p.mask&256!=0).then_some(Value::Live(3))
}
fn lower(mask:u64)->Result<u64,String>{
    if mask&512!=0 {Err("lower".into())} else {Ok(mask)}
}
fn evaluator(mask:&u64,p:&Plan,scope:&mut Image<true>)->Result<Value,&'static str>{
    p.note(7);scope.journal.push(1);
    if mask&1024!=0 {return Err("eval");}
    Ok(Value::Live(if scope.questions.is_some(){5}else{4}))
}
mod terminal_reload {
    use super::*;
    pub(super) fn is_carryable_root_slot(p:&Plan,_:SlotsId)->bool{p.note(10);true}
    pub(super) fn types_compatible(_:&(),_:u32,_:&Plan,_:u32)->bool{true}
}
struct Carry { old_plan:(),root_slots:Vec<(String,u32,Value)> }
#[derive(Default)]
struct Report { carried_slots:Vec<String>,reset_slots:Vec<String> }
struct Seed { carry:Carry,boot_inits:Vec<Option<Value>>,report:Report }
fn original<const CARRY:bool>(p:&Plan, state:&mut State, journal:&mut Vec<u32>,mut carry:Option<&mut Seed>)->Result<(),String>{
    const DATA:bool=true;
    let core=p;
    let router=(p.mask&128!=0).then_some(Value::Live(2));
    let changes=();
    const questions: ()=();
    if p.mask&1==0 {include!("original_init_step_0.rs");}
    else {include!("original_init_step_1.rs");}
    Ok(())
}
pub(super) fn cases(){
    for mask in 0u64..16384 {
        if mask&64!=0 {continue;}
        let row=Row{name:0,ty:0,owner:(mask&2!=0).then_some(()),late:mask&4!=0,init:0};
        let p=Plan{slots:vec![row],router:(mask&8!=0).then_some(SlotsId(0)),mask,log:Cell::new(0)};
        let mut state=State{graph:Graph{slots:vec![]}};
        if mask&1!=0 {state.graph.slots.push(Source{cell:Some(()),value:Value::Unit});}
        let mut seed=Seed{carry:Carry{old_plan:(),root_slots:vec![]},boot_inits:vec![],report:Report::default()};
        let carry=(mask&32!=0).then_some(&mut seed);
        let mut journal=Vec::new();
        let reply=if mask&16!=0 {original::<true>(&p,&mut state,&mut journal,carry)}
                  else {original::<false>(&p,&mut state,&mut journal,carry)};
        let status=match reply.as_ref().err().map(String::as_str){
            None=>0,
            Some("missing route table")=>13,
            Some("lower")=>14,
            Some("slot 0: \"eval\"")=>15,
            Some("slot 0 initializer violates its declared type")=>16,
            Some(s) if s.ends_with("initialized with a number that is not finite")=>17,
            Some("\"full\"")=>18,
            _=>panic!("{reply:?}"),
        };
        let seeded=match seed.boot_inits.as_slice(){[]=>0,[None]=>1,[Some(v)]=>v.id(),_=>panic!()};
        let installed=state.graph.slots.first().map_or(0,|s|if s.cell.is_none(){6}else{s.value.id()});
        super::record(&format!("init_step_{}",mask/512),234,"",&[],&[mask],0,&[status,p.log.get(),journal.len() as u64,seeded,installed]);
    }
}

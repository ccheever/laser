use exact_plan::{BindingKind, NodesId, Value};
use exact_core_plan::vocab::PropId;
use std::cell::Cell;
use std::collections::BTreeMap;
type SlotId=u32;
#[derive(Clone,Copy)]
enum FailureTarget { Head(usize), Tail(usize), Mutation(usize) }
struct Node { bindings:[u32;2],parent:Option<NodesId>,arm:Option<u32> }
struct Binding { kind:BindingKind,id:u16,expr:u32 }
struct Arm { region:u32 }
struct Region { subject:u32,parent:Option<NodesId>,arm:Option<u32> }
struct Plan { mutations:[();2] }
impl Plan {
    fn node(&self,id:NodesId)->Node {
        Node{bindings:[id.0*2,id.0*2+1],parent:None,arm:(id.0==1).then_some(0)}
    }
    fn binding(&self,id:&u32)->Binding {
        Binding{kind:BindingKind::Prop,id:if id%2==0 {PropId::TestId as u16}else{u16::MAX},expr:*id}
    }
    fn arm(&self,id:u32)->Arm { Arm{region:id} }
    fn region(&self,_:u32)->Region {Region{subject:7,parent:None,arm:None}}
    fn is_component_region(&self,_:u32)->bool {false}
    fn component_use(&self,_:exact_plan::ComponentUsesId)->Region {unreachable!()}
}
struct Slot { value:Value }
struct Slots { table:Vec<Slot>, cell:Cell<u64> }
impl Slots {
    fn get(&self,at:usize)->Option<&Slot> {
        self.cell.set(at as u64);
        self.table.get(at)
    }
}
struct Graph { slots:Slots }
struct State { graph:Graph,mutation_start:usize,log:Cell<u64>,stop:u32,error:bool }
struct Mounted;
impl Mounted {
    fn node(&self,slot:SlotId)->Option<NodesId>{(slot==2).then_some(NodesId(1))}
    fn declaration(&self,slot:SlotId)->Option<u32>{(slot==3).then_some(2)}
}
struct Session<const DATA:bool> {
    plan:Box<Plan>,state:Option<State>,core:Mounted,mounted:Mounted,
    seen:Cell<u64>,calls:Cell<u64>,kind:u64,
}
impl<const DATA:bool> Session<DATA> {
    fn occurrence(&self,slot:SlotId)->Option<&(u32,())>{
        self.seen.set(self.seen.get()*8+u64::from(slot)+1);
        (slot==1).then_some(&(0,()))
    }
    fn component_use_chain(&self,_:SlotId)->Vec<u32>{Vec::new()}
    fn failed_resource(&self,id:usize)->Option<(FailureTarget,&str)> {
        self.calls.set(self.calls.get()+1);
        if !DATA {return None;}
        match self.kind {1=>Some((FailureTarget::Head(id),"head")),2=>Some((FailureTarget::Tail(id),"tail")),_=>None}
    }
}
fn eval_reads_failure<const DATA:bool>(
    _: &Plan,s:&State,_:&BTreeMap<usize,Value>,ctx:Option<&()>,_:&[u32],expr:u32,t:FailureTarget
)->Result<bool,String>{
    let tag=match t {FailureTarget::Head(i)=>1+i,FailureTarget::Tail(i)=>4+i,FailureTarget::Mutation(i)=>7+i};
    s.log.set(s.log.get()*256+tag as u64*16+u64::from(ctx.is_some())*8+expr as u64);
    if expr==s.stop && s.error {Err("bound".into())}else{Ok(expr==s.stop)}
}
include!("original_read_step.rs");

fn case<const DATA:bool>(mask:u64,stop:u32){
    let mut table=(0..13).map(|_|Slot{value:Value::NONE}).collect::<Vec<_>>();
    let index=((mask>>4)&3) as usize;
    if mask&64!=0 {table[6+2*index].value=Value::some(Value::Unit);}
    let slots=Slots{table,cell:Cell::new(0)};
    let state=State{graph:Graph{slots},mutation_start:5,log:Cell::new(0),stop,error:mask&128!=0};
    let session=Session::<DATA>{plan:Box::new(Plan{mutations:[();2]}),
        state:(mask&2!=0).then_some(state),core:Mounted,mounted:Mounted,
        seen:Cell::new(0),calls:Cell::new(0),kind:(mask>>8)&3};
    let slots=if mask&8!=0 {[0,1,2,3]}else{[2,0,3,1]};
    let resource=(mask&4!=0).then_some(1);
    let mutation=(mask&8!=0).then_some(index);
    let result=match session.failure_read_target(&slots,resource,mutation){
        Ok(hit)=>hit as u64,Err(e)=>{assert_eq!(e,"bound");2}
    };
    let (cell,log)=session.state.as_ref().map_or((0,0),|s|(s.graph.slots.cell.get(),s.log.get()));
    super::record(&format!("read_step_{}_{}",stop,mask/256),222,"",&[],&[mask,stop.into()],0,
        &[result,session.calls.get(),cell,session.seen.get(),log]);
}
pub fn cases(){
    for mask in 0..1024 {
        for stop in [0,1,3,5,7] {
            if mask&1==0 {case::<false>(mask,stop)}else{case::<true>(mask,stop)}
        }
    }
}

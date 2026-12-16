use exact_plan::Value;
use exact_core_eval::ResourcePart;
use std::cell::Cell;

struct Row { name:usize }
#[derive(Clone,Copy)]
struct Id(u32);
struct Page { resource:Id }
struct Plan { resources:[Row;3],mutations:[Row;3],resource_pages:[Page;3] }
impl Plan {
    fn resource(&self,id:Id)->&Row { &self.resources[id.0 as usize] }
    fn str(&self,id:usize)->&'static str { ["a","b","c"][id] }
}
struct Book;
impl Book {
    fn cell(&self,index:usize,part:ResourcePart)->usize {
        match part {
            ResourcePart::Pending=>index*2,
            ResourcePart::Current=>index*2+1,
            ResourcePart::HasMore=>25+index*5,
            _=>unreachable!(),
        }
    }
}
struct Slot { value:Value }
struct Slots { table:Vec<Slot>,log:Cell<u64> }
impl Slots {
    fn note(&self,i:usize){ self.log.set(self.log.get()*64+i as u64+1); }
    fn get(&self,i:usize)->Option<&Slot> { self.note(i); self.table.get(i) }
}
impl std::ops::Index<usize> for Slots {
    type Output=Slot;
    fn index(&self,i:usize)->&Slot { self.note(i); &self.table[i] }
}
struct Graph { slots:Slots }
struct State { graph:Graph, data:Option<Book>, mutation_start:usize }
struct Session<const DATA:bool> { plan:Plan,state:Option<State>,mask:u64,values:[Value;3] }
enum FailureTarget { Head(usize),Tail }
impl<const DATA:bool> Session<DATA> {
    fn resource_value(&self,index:usize)->Option<&Value> {
        (self.mask&128!=0).then_some(&self.values[index])
    }
    fn failed_resource(&self,index:usize)->Option<(FailureTarget,&str)> {
        if self.mask&256!=0 {Some((FailureTarget::Head(index),"head"))}
        else if self.mask&512!=0 {Some((FailureTarget::Tail,"tail"))}
        else {None}
    }
}
include!("original_snapshot_step.rs");

fn number(v:Value)->u64 {
    match v {Value::Number(n)=>n as u64,_=>{assert_eq!(v,Value::NONE);0}}
}
fn case<const DATA:bool>(mask:u64) {
    let rows=||[Row{name:0},Row{name:1},Row{name:2}];
    let plan=Plan{resources:rows(),mutations:rows(),resource_pages:[2,0,1].map(|i|Page{resource:Id(i)})};
    let index=if mask&8!=0 {2}else{0};
    let name=if mask&16==0 {"unknown"}else{plan.str(index)};
    let start=if mask&1024!=0 {11}else{7};
    let mut table=(0..40).map(|i|Slot{value:Value::Number((i+1) as f64)}).collect::<Vec<_>>();
    table[2*index].value=Value::Bool(mask&32!=0);
    table[2*index+1].value=Value::Bool(mask&64!=0);
    table[start+2*index].value=Value::Bool(mask&32!=0);
    let mut state=State{graph:Graph{slots:Slots{table,log:Cell::new(0)}},
        data:(mask&4!=0).then_some(Book),mutation_start:start};
    if mask&2048!=0 { state.graph.slots.table.truncate(start+2*index+1); }
    let mut session=Session::<DATA>{plan,state:(mask&2!=0).then_some(state),mask,
        values:[71.,72.,73.].map(Value::Number)};
    for kind in [0,1,2] {
        if kind==2 && mask&2048!=0 {continue;}
        let mut out=[0;4];
        match kind {
            0=>if let Some((pending,failed,current,value,message))=session.resource_snapshot(name) {
                out[0]=1;
                out[1]=pending as u64+2*failed as u64+4*current as u64;
                out[2]=number(value);
                assert_eq!(message.as_deref(),failed.then_some("head"));
            },
            1=>if let Some((pending,value))=session.mutation_snapshot(name) {
                out[0]=1;out[1]=pending.into();out[2]=number(value);
            },
            _=>if let Some(values)=session.resource_tail(name) {
                out[0]=1;out[2]=values.into_iter().fold(0,|v,x|v*64+number(x));
            },
        }
        if let Some(s)=session.state.as_mut(){out[3]=s.graph.slots.log.replace(0);}
        super::record(&format!("snapshot_step_{}",mask/128),219,"",&[],&[kind,mask],0,&out);
    }
}
pub fn cases(){
    for mask in 0..4096 {
        if mask&1==0 {case::<false>(mask)}else{case::<true>(mask)}
    }
}

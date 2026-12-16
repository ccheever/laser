use exact_plan::Value;
use exact_core_eval::ResourcePart;
use std::cell::Cell;
use std::rc::Rc;

struct Row { name:usize }
struct Plan { resources:[Row;2] }
impl Plan {
    fn str(&self,id:usize)->&str { ["a","b"][id] }
}
struct Slot { value:Value }
struct Graph { slots:[Slot;4] }
#[derive(Clone,Default)]
struct Log(Rc<Cell<u64>>);
impl Log {
    fn add(&self,code:u64) {self.0.set(self.0.get()*16+code);}
}
struct Book { log:Log,mask:u64,stand_in:[Value;2],asked:[Value;2],seal:Option<String> }
impl Book {
    fn cell(&self,index:usize,part:ResourcePart)->usize {
        let offset=match part {
            ResourcePart::Failed=>0,
            ResourcePart::Pending=>1,
            _=>unreachable!(),
        };
        self.log.add(1+offset as u64);
        index*2+offset
    }
    fn resource_asked(&self,i:usize)->Option<&[Value]> {
        self.log.add(3);
        (self.mask&32!=0).then_some(&self.asked[i..])
    }
    fn stand_in(&self,i:usize)->&Value { self.log.add(5); &self.stand_in[i] }
    fn enable_accounts(&mut self)->String {
        self.log.add(6);
        self.seal.get_or_insert_with(||"new".to_owned()).clone()
    }
    fn account_seal(&self)->Option<&str> {self.log.add(7);self.seal.as_deref()}
}
struct State { graph:Graph, data:Option<Book> }
struct Session<const DATA:bool> { plan:Plan,state:Option<State>,mask:u64,log:Log,values:[Value;2] }
impl<const DATA:bool> Session<DATA> {
    fn resource_value(&self,index:usize)->Option<&Value> {
        self.log.add(4);
        (self.state.is_some() && self.mask&64!=0).then_some(&self.values[index])
    }
}
include!("original_book_step.rs");

fn seal(s:Option<&str>)->u64 {match s {Some("new")=>1,Some("old")=>2,None=>0,_=>unreachable!()}}
fn number(v:Option<&Value>)->u64 {
    match v {Some(Value::Number(n))=>*n as u64,None=>0,_=>unreachable!()}
}
fn case<const DATA:bool>(mask:u64) {
    let log=Log::default();
    let plan=Plan{resources:[Row{name:0},Row{name:1}]};
    let index=usize::from(mask&8!=0);
    let name=if mask&16==0 {"missing"}else if index==0 {"a"}else{"b"};
    let values=[11.,12.].map(Value::Number);
    let stand_in=if mask&512!=0 {values.clone()}else{[13.,14.].map(Value::Number)};
    let data=Book{log:log.clone(),mask,stand_in,asked:[21.,22.].map(Value::Number),
        seal:(mask&1024!=0).then(||"old".into())};
    let slots=core::array::from_fn(|i| Slot{value:Value::Bool((i/2==index)==(mask&(128<<(i%2))!=0))});
    let state=State{graph:Graph{slots},data:(mask&4!=0).then_some(data)};
    let mut s=Session::<DATA>{plan,state:(mask&2!=0).then_some(state),log:log.clone(),values,mask};
    let asked=number(s.resource_asked_by_name(name).and_then(|v|v.first()));
    let value=number(s.resource_by_name(name));
    let settled=number(s.resource_settled_value(name));
    let before=seal(s.account_seal());
    let enabled=seal(s.enable_accounts().as_deref());
    let after=seal(s.account_seal());
    super::record(&format!("book_step_{}",mask/128),221,"",&[],&[mask],0,
        &[asked,value,settled,before,enabled,after,log.0.get()]);
}
pub fn cases(){
    for mask in 0..2048 {
        if mask&1==0 {case::<false>(mask)}else{case::<true>(mask)}
    }
}

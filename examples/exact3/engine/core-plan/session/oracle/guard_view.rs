use exact_plan::{SlotsId,Value};
use std::cell::RefCell;
type Log=RefCell<Vec<u64>>;
struct Plan { router:Option<SlotsId> }
struct Session { plan:Plan }
struct Slot { value:Value }
struct Graph<'a> { slots:Slots<'a> }
struct State<'a> { graph:Graph<'a> }
struct Slots<'a> { log:&'a Log, values:[Option<Slot>;2] }
struct Changes<'a> { log:&'a Log, values:[Option<Value>;2] }
struct Candidate<'a> { changes:Changes<'a> }
impl Slots<'_> {
    fn get(&self,idx:usize)->Option<&Slot>{
        self.log.borrow_mut().push(2<<32|idx as u64);
        self.values[idx].as_ref()
    }
}
impl Changes<'_> {
    fn get(&self,idx:&usize)->Option<&Value>{
        self.log.borrow_mut().push(1<<32|*idx as u64);
        self.values[*idx].as_ref()
    }
}
fn value(tag:u64)->Option<Value>{
    match tag { 0=>None,1=>Some(Value::Bool(false)),2=>Some(Value::Bool(true)),_=>Some(Value::Unit) }
}
fn tag(v:Value)->u64 {
    match v {Value::Bool(false)=>1, Value::Bool(true)=>2, Value::Unit=>3, _=>unreachable!()}
}
include!("original_guard_view.rs");
pub fn cases() {
    for router in 0u64..3 {
        for hold in 0u64..3 {
            let session=Session{plan:Plan{router:(router<2).then_some(SlotsId(router as u32))}};
            let trace=format!("guard_view_{router}_{hold}");
            for bits in 0u64..256 {
                let log=Log::new(vec![]);
                let tags=[bits&3,bits>>2&3,bits>>4&3,bits>>6];
                let candidate=Candidate{changes:Changes{log:&log,values:[value(tags[0]),value(tags[1])]}};
                let slots=Slots{log:&log,values:[tags[2],tags[3]].map(|t|value(t).map(|value|Slot{value}))};
                let state=State{graph:Graph{slots}};
                let answer=session.read(&candidate,&state,(hold<2).then_some(hold as usize));
                let (v,holding)=answer.map_or((0,false),|(v,b)|(tag(v),b));
                let mut expected=vec![v,u64::from(holding),log.borrow().len() as u64];
                expected.extend(log.into_inner());
                super::record(&trace,192,"",&tags,&[router,hold],0,&expected);
            }
        }
    }
}

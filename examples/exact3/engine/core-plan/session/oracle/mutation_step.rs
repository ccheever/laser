use std::cell::{Cell,RefCell};
use std::collections::BTreeMap;
use exact_core_eval::Demand;

struct Plan { history:Cell<u64> }
struct State { data:Option<Book> }
struct Session { plan:Plan }
struct Row { name:u32, ty:() }
#[derive(Clone)]
struct Value(u64,bool);
struct Effects { value:Option<(u32,Value)>, refresh:Vec<usize> }
struct Book { calls:Cell<u64>, effects:RefCell<Result<Option<Effects>,u64>> }
type LocalWrites=Vec<()>;
enum ActionError {}
enum CoreFault { TypeMismatch }

impl Plan {
    fn slot(&self,id:u32)->Row { Row { name:id, ty:() } }
    fn str(&self,id:u32)->u32 { id }
}
impl ActionError {
    fn write(code:u64,_:u32)->u64 { code }
}
fn refuse(code:u64,_:CoreFault)->u64 { code }
fn check_value(plan:&Plan,_:(),value:&Value,_:bool)->Result<(),u64> {
    plan.history.set(plan.history.get()*10+value.0);
    if value.1 { Err(value.0) } else { Ok(()) }
}
impl Book {
    fn mutations(&self,_:&Plan,_:(),writes:&[(u32,Value)],_:(),_:())->Result<Option<Effects>,u64> {
        self.calls.set(1+writes.len() as u64);
        self.effects.replace(Ok(None))
    }
}
include!("original_mutation.rs");

pub fn cases() {
    for flags in 0u64..16 {
        let label=format!("mutation_step_{flags}");
        for n in [0u64,1,3] {
            for fail in 0..5 {
                for outcome in 0..4 {
                    let s=Session{plan:Plan{history:Cell::new(0)}};
                    let refresh=if flags&4==0 { vec![] } else { vec![9,1,1,usize::MAX] };
                    let report=match outcome {
                        0=>Ok(None),
                        3=>Err(7),
                        _=>Ok(Some(Effects{value:(outcome==2).then_some((0,Value(4,fail==4))),refresh})),
                    };
                    let state=State { data:(flags&2!=0).then(||Book {
                        calls:Cell::new(0), effects:RefCell::new(report),
                    })};
                    let mut demands=BTreeMap::new();
                    if flags&8!=0 {
                        demands.insert(1,Demand::More);
                        demands.insert(9,Demand::Retry);
                    }
                    let writes=(0..n).map(|i|((i%2) as u32,Value(i+1,i+1==fail))).collect();
                    let code=if flags&1!=0 {s.check::<true>(&state,writes,&mut demands)}
                             else {s.check::<false>(&state,writes,&mut demands)};
                    let mut answer=vec![state.data.as_ref().map_or(0,|b|b.calls.get()),
                        s.plan.history.get(),code.err().unwrap_or(0),demands.len() as u64];
                    for (id,kind) in demands {
                        answer.extend([id as u64,match kind {
                            Demand::Observe=>0,Demand::More=>1,Demand::Retry=>2,
                            Demand::MoreOrRetry=>3,Demand::Refresh=>4,
                        }]);
                    }
                    super::record(&label,187,"",&[],&[flags,n,fail,outcome],0,&answer);
                }
            }
        }
    }
}

use std::cell::RefCell;
use std::collections::BTreeMap;
use exact_plan::{SlotsId,Value};

struct Plan(u32);
struct Slot { owner: Option<()> }
struct Session { plan:Plan }
struct State { graph:(), now_ms:f64, settled_ms:f64 }
struct Writes<'a> { log:&'a RefCell<Vec<u64>>, fail:u32 }
type Equivalent=fn(&Value,&Value)->bool;
impl Plan {
    fn slot(&self,id:SlotsId)->Slot {
        Slot{owner:(self.0&(1<<(id.0%10))!=0).then_some(())}
    }
}
impl Writes<'_> {
    fn push(&self,local:bool,id:u32,v:u64)->Result<(),u32>{
        self.log.borrow_mut().extend([id as u64 | (u64::from(local)<<32),v]);
        if id==self.fail { Err(id) } else { Ok(()) }
    }
    fn stage(&self,_:&(),_:(),id:usize,v:u64,_:&mut (),_:Equivalent)->Result<(),u32>{
        self.push(false,id as u32,v)
    }
}
struct Context<'a>(Writes<'a>);
impl Context<'_>{
    fn stage(&self,_:&mut (),id:u32,v:u64,_:Equivalent)->Result<(),u32>{
        self.0.push(true,id,v)
    }
}
include!("original_candidate.rs");

pub fn cases() {
    for mask in 0..16 {
        let session=Session{plan:Plan(mask)};
        for n in 0..=4 {
            for fail in [10,11,12,13,14] {
                for (now_ms,settled_ms) in [(0.,-0.),(1.,1.),(1.,2.),(f64::NAN,f64::NAN)] {
                    let state=State { graph:(), now_ms,settled_ms };
                    let log=RefCell::new(Vec::new());
                    let writes=(10..10+n).rev().map(|id|(SlotsId(id),id as u64*991)).collect::<BTreeMap<_,_>>();
                    let mut args=Vec::new();
                    for (id,v) in &writes {
                        args.extend([id.0 as u64,u64::from(session.plan.slot(*id).owner.is_some()),*v]);
                    }
                    let stage=Writes{log:&log,fail};
                    let ctx=Context(Writes{log:&log,fail});
                    let result=session.apply(&state,writes,stage,ctx);
                    let mut expected=vec![u64::from(changed(&state)),result.err().unwrap_or(0) as u64];
                    expected.extend(log.into_inner());
                    super::record(&format!("candidate_stage_{mask}"),190,"",&args,
                        &[now_ms.to_bits(),settled_ms.to_bits(),fail as u64],0,&expected);
                }
            }
        }
    }
}

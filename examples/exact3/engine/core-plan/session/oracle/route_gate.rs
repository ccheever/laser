use std::cell::Cell;
use std::collections::BTreeMap;
use exact_plan::SlotsId;
use exact_core::CoreFault;

struct State { graph:Graph, routes:Option<Routes>, router:Option<Link> }
struct Graph { slots: Vec<Slot> }
struct Slot { value:Value }
struct Plan { router:Option<SlotsId> }
#[derive(Clone,Copy)]
struct Link(bool);
struct Routes(Cell<u64>);
struct Value { next:u64, ids:Vec<u64>, available:bool, tag:u64 }
struct Router { next:u64, tabs:Vec<Tab> }
struct Tab { stack:Vec<Visit> }
struct Visit { id:u64 }
struct Session { plan:Plan }
enum ActionError { RouterRefused }
fn refuse(_:ActionError,_:CoreFault) {}

impl Link {
    fn admits(&self,_:&Plan,r:&Routes,_:&Value)->bool {
        r.0.set(10*r.0.get()+1);
        self.0
    }
}
impl Routes {
    fn router(&self,v:&Value)->Option<Router> {
        self.0.set(10*self.0.get()+v.tag);
        v.available.then(||Router { next:v.next, tabs:v.ids.chunks(2).map(|ids|
            Tab { stack:ids.iter().map(|&id|Visit{id}).collect() }).collect() })
    }
}
include!("original_route.rs");

pub fn cases() {
    for flags in 0u64..256 {
        let session=Session{plan:Plan{router:(flags&1!=0).then_some(SlotsId(0))}};
        let label=format!("route_gate_{}",flags/32);
        for (old,new,ids) in [
            (0,0,&[][..]), (0,1,&[0]), (7,8,&[]), (7,6,&[7]),
            (7,8,&[7,8,6]), (7,8,&[7,8,7]),(u64::MAX-1,u64::MAX,&[u64::MAX]),
        ] {
            let state=State {
                graph:Graph { slots:vec![Slot { value: Value {
                    next:old,ids:vec![],available:flags&64!=0,tag:2,
                }}]},
                routes:(flags&4!=0).then(||Routes(Cell::new(0))),
                router:(flags&8!=0).then_some(Link(flags&16!=0)),
            };
            let mut writes=BTreeMap::new();
            if flags&2!=0 {
                writes.insert(SlotsId(0),Value{next:new,ids:ids.to_vec(),available:flags&128!=0,tag:3});
            }
            let answer=session.check(&state,writes,flags&32!=0);
            let log=state.routes.as_ref().map_or(0,|r|r.0.get());
            super::record(&label,186,"",ids,&[flags,old,new],0,
                &[answer.map_or(7,|reset|5+u64::from(reset)),log]);
        }
    }
}

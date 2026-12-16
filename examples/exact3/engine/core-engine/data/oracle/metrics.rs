mod ce_bindings {include!("abi/data.rs");}
use std::{cell::Cell, panic::{catch_unwind,AssertUnwindSafe}};
struct Calls {
    keep_finished: Cell<bool>,
    ticket_visits: Cell<usize>,
    settled: Cell<usize>,
}
struct Engine {calls: Calls}
impl Engine {
    fn stock(&self) {
        // STOCK
    }
    fn adapted(&self) {
        // ADAPTER
    }
}
fn main(){
    std::panic::set_hook(Box::new(|_|{}));
    let mut cases=0;
    let mut panics=0;
    let edge=[0,1,2,usize::MAX-2,usize::MAX-1,usize::MAX];
    for visits in edge {
        for settled in edge {
            for keep in [false,true] {
                let exercise=|method:fn(&Engine)|{
                    let e=Engine{calls:Calls{keep_finished:Cell::new(keep),
                        ticket_visits:Cell::new(visits),settled:Cell::new(settled)}};
                    let panic=catch_unwind(AssertUnwindSafe(||method(&e))).is_err();
                    (panic,e.calls.ticket_visits.get(),e.calls.settled.get())
                };
                let expected=exercise(Engine::stock);
                let got=exercise(Engine::adapted);
                assert_eq!(got,expected,"visits={visits} settled={settled} keep={keep}");
                cases+=1;
                panics+=usize::from(expected.0);
            }
        }
    }
    println!("{{\"inputs\":{cases},\"panics\":{panics}}}");
}

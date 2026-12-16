use std::cell::{Cell,RefCell};
use std::rc::Rc;
type Counts=std::collections::BTreeMap<String,usize>;
trait ActionHook {fn serial(&self)->usize;}
struct Hook { id:usize, dropped:Rc<Cell<usize>> }
impl ActionHook for Hook {fn serial(&self)->usize {self.id}}
impl Drop for Hook {
    fn drop(&mut self) {self.dropped.set(self.dropped.get()|(1<<self.id));}
}
struct State {action_hook:Option<Rc<RefCell<dyn ActionHook>>>}
struct Session {state:Option<State>}
include!("original_hook_step.rs");

pub fn cases(){
    let empty=Counts::new();
    for mounted in [false,true] {
        for sequence in 0..64 {
            let name=format!("hook_step_{}_{sequence}",u8::from(mounted));
            super::record(&name,0,"",&[],&[0,1,mounted.into(),u32::MAX.into()],0,&[0,mounted.into()]);
            let mut session=Session{state:mounted.then_some(State{action_hook:None})};
            let dropped=Rc::new(Cell::new(0));
            for id in 0..6 {
                let set=sequence&(1<<id)!=0;
                let old=session.state.as_ref().and_then(|s|s.action_hook.as_ref()).map(|r|r.borrow().serial());
                let hook=set.then(||Rc::new(RefCell::new(Hook{id,dropped:dropped.clone()})) as Rc<RefCell<dyn ActionHook>>);
                session.set_action_hook(hook);
                let present=session.needs_geometry(&empty);
                let bits=dropped.replace(0);
                let retired=old.is_some_and(|ordinal|bits&(1<<ordinal)!=0);
                let installed=set && bits&(1<<id)==0;
                assert_eq!(present,installed);
                if let Some(h)=session.state.as_ref().and_then(|s|s.action_hook.as_ref()){
                    assert_eq!(h.borrow().serial(),id);
                }
                super::record(&name,225,"",&[],&[if set{1}else{2}],0,&[present.into(),retired.into(),installed.into()]);
                super::record(&name,225,"",&[],&[0],0,&[present.into(),0,0]);
            }
        }
    }
}

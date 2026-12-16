// Keep rustc's two settings independent. Only the borrowed plan layout
// is a fixture. Both method bodies and the split calculation are inserted
// verbatim at check time.
mod k {include!("overflow_io.rs");}
mod exact_plan {
    pub struct Id(pub u32);
    pub struct Split {pub route:Id,pub width:u32,pub min_pane:u32,pub max_pane:u32}
    pub enum RoutePresentation {Sheet,ModalOnCompact,Other}
    pub struct Route {pub presentation:RoutePresentation,pub detents:u32}
    pub struct Handler {pub event:u8}
    pub struct Plan {pub route_splits:Vec<Split>,pub routes:Vec<Route>,pub handlers:Vec<Handler>}
    impl Plan { pub fn str(&self,_:u32)->&str {""} }
}
mod selection {pub fn keyboard_geometry(_:&crate::exact_plan::Plan)->bool{false}}
mod window_hooks {
    use crate::exact_plan;
    /* split */
    pub fn route_detent_specs(_:&exact_plan::Plan)->Vec<(u32,Vec<String>)>{vec![]}
}
#[derive(Clone,Default,Debug,PartialEq)]
struct SwiftHooks {
    window_host:bool,keyboard_geometry:bool,resident:bool,in_app_abi:bool,in_app_styled:bool,
    route_split:bool,modal_sheets:bool,window_split_acceptance:bool,
    route_splits:Vec<(u32,u32,u32,u32)>,route_detents:Vec<(u32,Vec<String>)>
}
mod implementation {
    use super::*;
    impl SwiftHooks {
        /* original */
        /* adapter */
    }
}
fn main(){
    use exact_plan::*;
    let mut checked=0;
    for id in [0,1,u32::MAX-1,u32::MAX] {
        let plan=Plan{routes:vec![],handlers:vec![],route_splits:vec![Split{route:Id(id),width:0,min_pane:0,max_pane:1}]};
        let mut a=SwiftHooks{route_splits:vec![(4,3,2,1)],route_detents:vec![(5,vec![])],..Default::default()};
        let mut b=a.clone();
        use std::panic::{catch_unwind,AssertUnwindSafe};
        let ra=catch_unwind(AssertUnwindSafe(||a.configure_window_hosts(&plan,true,true,true,true,true)));
        let rb=catch_unwind(AssertUnwindSafe(||b.probe_configure_window_hosts(&plan,true,true,true,true,true)));
        assert_eq!(ra.is_ok(),rb.is_ok());
        assert_eq!(a,b);
        if id==u32::MAX {assert_eq!(ra.is_err(),std::env::args().nth(1).unwrap()=="yes");}
        checked+=1;
    }
    println!("{checked}");
}

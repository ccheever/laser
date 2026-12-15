use pc_bridge::ffi;
#[path="adapter/profile.rs"] mod readings;
use std::time::Instant;
#[test]
fn partition(){
    let mut p=readings::Profile::default();
    for i in 0..4{
        p.record(Instant::now(),"velocity",i,0,19);
        p.relax(Instant::now(),0,i,[19,19],true);
    }
    p.narrow(Instant::now(),2,0,1);
    p.contact(1,1);
    p.check_pile(1,1,19);
    p.print(&["sphere","pill","box"],0);
}

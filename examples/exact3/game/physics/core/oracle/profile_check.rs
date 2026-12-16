use pc_bridge::ffi;
#[path="adapter/profile.rs"] mod readings;
use std::time::Instant;
#[test]
fn partition(){
    let mut p=readings::Profile::default();
    p.check_readings();
    for i in 0..4{
        p.record(Instant::now(),"velocity",i,0,19);
        p.relax(Instant::now(),0,i,[19,19],true);
    }
    p.narrow(Instant::now(),2,0,1);
    p.contact(1,1);
    p.check_pile(1,1,19);
    p.print(&["sphere","pill","box"],0);
}

use pc_bridge::ffi as pc_abi;
include!("adapter/terminal.rs");
include!(concat!(env!("S"),"/terminal.rs"));

#[test]
fn terminal_probes(){
    for distance in [0,1,2,31,65535,65536,80000]{
        let from=f32::from_bits(1f32.to_bits()-distance);
        for offset in [0,1,3,18,65536,99999]{
            let limit=f32::from_bits(1f32.to_bits()-offset);
            let mut work=0;
            let expected=terminal(from,1.,1.,limit,&mut work).unwrap();
            let actual=pc_terminal(from,1.,1.,|t,_|Ok::<_,()>((if t<=limit{2.}else{0.5},false))).unwrap();
            assert_eq!(actual,(expected,work));
        }
    }
}

// Exercise the same public methods and inspect both sides after unwinding.
#![allow(dead_code, private_interfaces)]
use pc_bridge::ffi;
type Snapshot = (bool, u128, u64, u64, u64, u64, u64);
macro_rules! exercise {
    () => {
        pub fn run(mode:u32)->super::Snapshot {
            use std::panic::{catch_unwind, AssertUnwindSafe};
            let mut p=Profile::default();
            let failed=catch_unwind(AssertUnwindSafe(|| match mode {
                0=>p.narrow(Instant(7),1,0,5),
                1=>p.contact(3,5),
                2=>p.relax(Instant(1),3,0,[8,9],true),
                3=>{p.record(Instant(7),"x",0,0,u64::MAX);p.record(Instant(5),"x",0,0,1);},
                4=>{p.record(Instant(u128::MAX),"x",0,0,1);p.record(Instant(5),"x",0,0,2);},
                5=>p.contact(3,usize::MAX),
                6=>p.narrow(Instant(7),1,0,usize::MAX),
                _=>unreachable!()
            })).is_err();
            state(&p,failed,mode)
        }
    }
}
mod stock {
    include!(concat!(env!("S"),"/profile.rs"));
    exercise!();
    fn state(p:&Profile,failed:bool,mode:u32)->super::Snapshot{
        let r=match mode {
            2=>p.stages[&("refresh",0,0)],
            3|4=>p.stages[&("x",0,0)],
            _=>p.pairs[0][1]
        };
        (failed,r.ns,r.work,r.calls,p.solved[3],p.stages.len() as u64,
         p.stages.get(&("relax",0,0)).map_or(0,|v|v.ns as u64))
    }
}
mod live {
    include!(concat!(env!("S"),"/profile_limits_adapter.rs"));
    exercise!();
    fn state(p:&Profile,failed:bool,mode:u32)->super::Snapshot{
        let at=if matches!(mode,2..=4){119}else{4};
        (failed,number(p.data[at],p.data[at+1]),p.data[at+2],p.data[at+3],
         p.data[108],p.profile.stages as u64,if p.profile.stages==2{p.data[127]}else{0})
    }
}
fn main(){
    std::panic::set_hook(Box::new(|_|{}));
    for mode in 0..7 {
        let (a,b)=(stock::run(mode),live::run(mode));
        if a!=b {eprintln!("profile case {mode} stock {a:?} live {b:?}");std::process::exit(1);}
    }
}

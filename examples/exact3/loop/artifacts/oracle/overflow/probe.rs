use std::panic::catch_unwind;
mod art_abi;
use art_abi::*;
#[derive(Debug,PartialEq,Clone)]
struct Output { success:bool, timed_out:bool, code:Option<i32>, elapsed_ms:u64, cpu_ms:u64 }
// RUST_COUNT
// K_COUNT
// FOLD

fn main() {
    std::panic::set_hook(Box::new(|_|{}));
    let checked=std::env::args().nth(1).unwrap()=="yes";
    for n in [0,1,2,u64::MAX]{
        let log=format!("running {} tests\nrunning {} tests",u64::MAX,n);
        let a=catch_unwind(||rust_count(&log)).ok();
        let b=catch_unwind(||libtest_count(&log)).ok();
        assert_eq!(a,b);
        assert_eq!(a.is_none(),checked && n!=0);
    }
    for (elapsed_ms,cpu_ms) in [(1,1),(u64::MAX,0),(0,u64::MAX),(u64::MAX,u64::MAX)] {
        // Both implementations return a local total or unwind. Only
        // the input and the published result cross the call boundary.
        let run=Output{success:false,timed_out:true,code:Some(2),elapsed_ms,cpu_ms};
        let before=run.clone();
        let initial=Output{success:true,timed_out:false,code:Some(0),elapsed_ms:1,cpu_ms:1};
        let a=catch_unwind(||{
            let mut total=initial.clone();
            let output=&run;
// RUST_FOLD
            total
        }).ok();
        let b=catch_unwind(||{
            let mut total=initial.clone();
            let mut rows=artifact_output(&total,0).to_vec();
            folded(&mut rows,&mut total,&run,false);
            total
        }).ok();
        assert_eq!(a,b);
        assert_eq!(a.is_none(),checked && (elapsed_ms==u64::MAX || cpu_ms==u64::MAX));
        assert_eq!(run,before);
    }
}

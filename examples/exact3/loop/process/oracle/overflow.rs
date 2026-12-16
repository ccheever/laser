// rustc builds this probe with overflow checks and debug assertions
// varied independently. Mirror the two fields read by the Rust closure.
#[path="abi/process.rs"] mod k;
mod libc {
    #[allow(non_camel_case_types)]
    pub struct timeval {pub tv_sec:i64,pub tv_usec:i64}
}
// ADAPTER
fn main(){
    std::panic::set_hook(Box::new(|_|{}));
    // PINNED_MICROS
    let mut cases=0;
    let mut panics=0;
    let max=18_446_744_073_709u64;
    for (a,b,c,d) in [(0u64,0u64,0u64,0u64),(max,551615,0,0),(max,551616,0,0),
        (0,0,max,551616),(max+1,0,0,0),(0,0,max+1,0),(u64::MAX,0,0,0),
        (max,1,0,551615),(max/2,500000,max/2+1,51616),(2,999,1,2)] {
        let rust=std::panic::catch_unwind(||micros(libc::timeval{tv_sec:a as i64,tv_usec:b as i64})
            +micros(libc::timeval{tv_sec:c as i64,tv_usec:d as i64})).ok();
        let k=std::panic::catch_unwind(||lo_usage(a,b,c,d)).ok();
        assert_eq!(rust,k,"usage {a} {b} {c} {d}");
        cases+=1;
        if rust.is_none(){panics+=1;}
    }
    println!("{cases} {panics}");
}

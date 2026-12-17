#![no_std]
// Benchmark-only optimized Rust. Not used by the compiler or generated code.
#[no_mangle]
pub unsafe extern "C" fn rust_carry(d:*const u64,nd:u32,u:*const u64,nu:u32,
    inc:*mut u64,ni:u32,out:*mut u64,no:u32)->u64 {
    if nd!=nu || nd!=ni || nd!=no || nd&3!=0 { return 0; }
    let mut c=[0u64;4];
    let mut r=nd as usize;
    while r!=0 {
        r-=4;
        for k in 0..4 {
            let m=c[k]&!*d.add(r+k);
            *out.add(r+k)=m;
            c[k]=m|*u.add(r+k);
            *inc.add(r+k)=c[k];
        }
    }
    1
}
#[no_mangle]
pub unsafe extern "C" fn rust_unfold(data:*mut u64,n:u32)->u64 {
    if n<2 { return 1; }
    let mut previous=*data;
    for i in 1..n as usize {
        let word=*data.add(i);
        if word==0 { return 0; }
        previous^=word;
        *data.add(i)=previous;
    }
    1
}
// A second carry strategy: independent lanes, mirroring public.src's schedule.
#[no_mangle]
pub unsafe extern "C" fn rust_lanes(d:*const u64,nd:u32,u:*const u64,nu:u32,
    inc:*mut u64,ni:u32,out:*mut u64,no:u32)->u64 {
    if nd!=nu || nd!=ni || nd!=no || nd&3!=0 { return 0; }
    for k in 0..4 {
        let mut c=0u64;
        let mut r=nd as usize;
        while r!=0 {r-=4; let m=c&!*d.add(r+k);*out.add(r+k)=m;c=m|*u.add(r+k);*inc.add(r+k)=c;}
    }
    1
}

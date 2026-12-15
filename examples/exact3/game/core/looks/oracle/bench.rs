use exact_game_core::Tick;
#[path="restarts.rs"]
mod restarts;
use restarts::{Observer,Event,Restart};
use std::hint::black_box;
use std::time::Instant;
#[allow(dead_code,unused_imports)]
mod gc { include!(env!("LOOKS_ABI")); }
fn rust() -> u64 {
    let mut observer=Observer::default();
    let mut sum=0;
    for i in 0..50000 {
        let n=i*3;
        observer.since(Some(n),n);
        observer.event(Event::Clear(n+1));
        observer.event(Event::Restored(Tick(black_box(i+1))));
        observer.event(Event::Begin(n+2));
        if let Some(Restart::Restore(t))=observer.since(Some(n),n+2) {sum+=t.0;}
    }
    sum
}
fn k() -> u64 {
    let mut s=[0u64;16];
    let mut sum=0;
    for i in 0..50000 {
        let n=i*3;
        gc::gc_looks_restart_step(&mut s,3,n,n,true,false).unwrap();
        gc::gc_looks_restart_step(&mut s,1,n+1,0,false,false).unwrap();
        gc::gc_looks_restart_step(&mut s,2,black_box(i+1),0,false,false).unwrap();
        gc::gc_looks_restart_step(&mut s,0,n+2,0,false,false).unwrap();
        if gc::gc_looks_restart_step(&mut s,3,n,n+2,true,false).unwrap()==1 {sum+=s[15];}
    }
    sum
}
fn main(){
    println!("50000 restores, Rust state {} bytes plus {} byte observer, K {} bytes",
        size_of::<restarts::Restarts>(),size_of::<Observer>(),size_of::<[u64;16]>());
    println!("pair,rust_ns,k_ns");
    for i in 0..8 {
        let mut samples=[0;2];
        for j in [i%2,1-i%2] {
            let t=Instant::now();
            let result=if j==0 {rust()} else {k()};
            samples[j]=t.elapsed().as_nanos();
            assert_eq!(result,1250025000);
        }
        println!("{i},{},{}",samples[0],samples[1]);
    }
}

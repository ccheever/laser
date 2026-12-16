// Compare an entire graph build, including the adapter and all inserts.
// Keep allocation accounting out of the timed executable.
use std::collections::BTreeMap;
use std::hint::black_box;
use std::path::{Path,PathBuf};

mod bridge {
    include!("abi/packages.rs");
    BRIDGE
}
mod port {
    use super::*;
    ADAPTER
    pub fn build(inputs:&[PathBuf])->Graph {
        let mut g=Graph::default();
        for (i,p) in inputs.iter().enumerate(){g.insert((i%3) as u8,p).unwrap();}
        g
    }
    pub fn check(g:&Graph,id:u8,paths:&BTreeMap<String,PathBuf>){
        assert!(g.input(3+id).values().eq(paths.values().map(PathBuf::as_path)));
    }
}

ORIGINAL
fn stock(inputs:&[PathBuf])->Graph {
    let mut g=Graph::default();
    for (i,p) in inputs.iter().enumerate(){
        match i%3{
            0=>unique(&mut g.packages,p,"Swift package"),
            1=>unique(&mut g.frameworks,p,"framework"),
            _=>unique(&mut g.bundles,p,"resource bundle"),
        }.unwrap()
    }
    g
}

#[cfg(meter)]
mod bytes {
    use std::alloc::{GlobalAlloc,Layout,System};
    use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};
    static LIVE:AtomicUsize=AtomicUsize::new(0);
    static PEAK:AtomicUsize=AtomicUsize::new(0);
    struct Counter;
    #[global_allocator]
    static HEAP:Counter=Counter;
    unsafe impl GlobalAlloc for Counter {
        unsafe fn alloc(&self,l:Layout)->*mut u8{
            let p=System.alloc(l);
            if !p.is_null(){PEAK.fetch_max(LIVE.fetch_add(l.size(),Relaxed)+l.size(),Relaxed);}
            p
        }
        unsafe fn dealloc(&self,p:*mut u8,l:Layout){
            LIVE.fetch_sub(l.size(),Relaxed);
            System.dealloc(p,l)
        }
    }
    pub fn measure<T>(build:impl FnOnce()->T)->[usize;3]{
        let start=LIVE.load(Relaxed);
        PEAK.store(start,Relaxed);
        let graph=build();
        let out=[std::mem::size_of::<T>(),LIVE.load(Relaxed)-start,PEAK.load(Relaxed)-start];
        drop(graph);
        assert_eq!(start,LIVE.load(Relaxed));
        out
    }
}

#[cfg(not(meter))]
fn time<T>(f:fn(&[PathBuf])->T,inputs:&[PathBuf],reps:usize)->u128{
    let t=std::time::Instant::now();
    for _ in 0..reps{black_box(f(black_box(inputs)));}
    t.elapsed().as_nanos()
}

fn main(){
    for n in [3,12,48] {
        let inputs:Vec<_>=(0..n).map(|i|{
            let suffix=["",".framework",".bundle"][i%3];
            PathBuf::from(format!("/app/modules/local/SDK/Kit{:03}{suffix}",(i*17)%n))
        }).collect();
        let (k,r)=(port::build(&inputs),stock(&inputs));
        for (i,paths) in [&r.packages,&r.frameworks,&r.bundles].into_iter().enumerate(){
            port::check(&k,i as u8,paths);
        }
        #[cfg(meter)]
        println!("[{n},{:?},{:?}]",bytes::measure(||port::build(&inputs)),bytes::measure(||stock(&inputs)));
        #[cfg(not(meter))]
        for i in 0..19 {
            let reps=12_000/n;
            let mut ns=[0;3];
            for j in 0..3 {
                let arm=(i+j)%3;
                ns[arm]=if arm==0{time(port::build,&inputs,reps)}else{time(stock,&inputs,reps)};
            }
            if i>=2{println!("[{n},{reps},{ns:?}]");}
        }
    }
}

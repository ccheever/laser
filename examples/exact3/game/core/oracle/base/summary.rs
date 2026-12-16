#![allow(dead_code, unused_imports)]
use exact_game_core::*;
use std::sync::atomic::{AtomicUsize,Ordering::SeqCst};
include!("summary_game.rs");
static CALLS:AtomicUsize=AtomicUsize::new(0);

struct Sample;
impl Game for Sample {
    type Args=u32;
    fn registration()->Registration { Registration::new().list(list()) }
    fn setup(w:&mut World,n:&u32) {
        for x in [9u32,2,7,5,0,9,1,1,6].into_iter().take(*n as usize) {
            eprintln!("{x}");
            w.spawn(Source(x));
        }
    }
    fn tick(_: &mut World,_:&Input,_:&u32) {}
    fn present(w:&Read,p:&mut Present,_:&Settings) {
        let local=String::from("first");
        let sum=w.shared_fold(17u32,|total,e:&Source|{
            CALLS.fetch_add(1,SeqCst);
            total+e.0
        });
        let digits=w.shared_fold((local.as_str(),4u64),|(name,total),e:&Source|{
            CALLS.fetch_add(1,SeqCst);
            (name,10*total+u64::from(e.0))
        });
        for _ in 0..3 {
            p.global(|_| {
                let v=sum();
                println!("{v}\n{}",CALLS.load(SeqCst));
                let (name,value)=digits();
                println!("{}\n{value}\n{}",name.len(),CALLS.load(SeqCst));
            });
        }
    }
}
fn main(){
    for n in [0,1,2,3,6,9] {
        eprintln!("{n}");
        CALLS.store(0,SeqCst);
        let mut sim=Sim::new::<Sample>(n,1,Identity::default()).unwrap();
        sim.present(&Settings::default());
    }
}

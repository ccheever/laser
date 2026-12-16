use exact_game_core::*;
use std::panic::{catch_unwind,AssertUnwindSafe};
include!("slot_types.rs");
struct GameWithScratch;
impl Game for GameWithScratch {
    type Args=();
    fn registration()->Registration { Registration::new() }
    fn setup(_: &mut World,_:&()) {}
    fn tick(_: &mut World,_:&Input,_:&()) {}
}
fn main() {
    std::panic::set_hook(Box::new(|_|{}));
    let mut sim=Sim::new::<GameWithScratch>((),1,Identity::default()).unwrap();
    for epoch in 0..12u64 {
        let n=[1,4,5,0,9,17,3,7,33,1,65,0][epoch as usize];
        let value=epoch*37+4;
        let arm=epoch%3==0;
        for v in [n,value,arm as u64] {eprintln!("{v}");}
        sim.edit(|w| {
            w.with_scratch::<Buffer,_>(|w,b| {
                println!("{}",b.0.len());
                println!("{}",b.0.capacity());
                for i in 0..n { b.0.push(value+i); }
                println!("{}",b.0.capacity());
                let nested=catch_unwind(AssertUnwindSafe(|| w.with_scratch::<Buffer,_>(|_,_|())));
                println!("{}",nested.is_err() as u64);
                w.with_scratch::<Leaking,_>(|_,l| {println!("{}",l.0);l.0+=value;});
            });
            w.with_scratch::<Buffer,_>(|_,b| {
                println!("{}",b.0.len());
                println!("{}",b.0.iter().copied().sum::<u64>());
            });
            w.with_scratch::<Leaking,_>(|_,l| println!("{}",l.0));
            let bad=catch_unwind(AssertUnwindSafe(|| {
                w.with_scratch::<Panics,_>(|_,p| {
                    p.values.push(7);
                    panic!("callback seed")
                });
            })).unwrap_err();
            println!("{}",if bad.downcast_ref::<&str>()==Some(&"clear seed") {2} else {1});
            w.with_scratch::<Panics,_>(|_,p| {
                println!("{}",p.values.len());
                println!("{}",p.values.capacity());
                p.panic_clear=arm;
                p.values.push(217);
            });
            w.with_scratch::<Panics,_>(|_,p| println!("{}",p.values[0]));
        });
    }
}

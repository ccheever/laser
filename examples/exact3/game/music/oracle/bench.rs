#[allow(unused)]
mod k {include!(env!("K_BINDINGS"));}
use exact_game_core::Tick;
use exact_game_music::tick_frame_count;
use std::{hint::black_box,time::Instant};
fn main() {
    let mut reference=None;
    for round in 0..3 {
        for use_k in [round%2==1,round%2==0] {
            let start=Instant::now();
            let mut sum=0u64;
            for tick in 0..1_000_000 {
                let args=(black_box(tick),black_box(44100),black_box(120));
                let n=if use_k{k::game_music_tick(args.0,args.1,args.2).unwrap()}else{u32::try_from(tick_frame_count(Tick(args.0),args.1,args.2)).unwrap()};
                sum+=black_box(n) as u64;
            }
            let ns=start.elapsed().as_nanos();
            assert_eq!(*reference.get_or_insert(sum),sum);
            println!("tick-frame-count,{round},{},{ns},{sum}",if use_k{"K"}else{"Rust"});
        }
    }
}

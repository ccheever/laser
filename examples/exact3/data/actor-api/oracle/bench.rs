use exact_data_actor_api::{DurableOpId, StrictState};
use std::{hint::black_box, time::Instant};
mod k {
    include!(env!("K_BINDINGS"));
}
fn sample(laser: bool) -> u128 {
    let start = Instant::now();
    let mut count = 0;
    for i in 0..200000 {
        let op = black_box(i);
        let aid = black_box(i + 1);
        if laser {
            let mut s = [0; 4];
            for (event, arg) in [(0, op), (2, aid), (5, 0)] {
                assert_eq!(k::actor_strict(&mut s, event, arg).unwrap(), 0);
            }
            count += k::actor_strict(&mut s, 12, 0).unwrap();
            black_box(s);
        } else {
            let s = StrictState::begin(DurableOpId(op))
                .on_store_commit_ok(aid)
                .unwrap()
                .authorize_external_attempt()
                .unwrap();
            count += s.can_send_request_bytes() as u32;
            black_box(s);
        }
    }
    assert_eq!(count, 200000);
    start.elapsed().as_nanos()
}
fn main() {
    let side = std::env::args().nth(1);
    if let Some(name) = side {
        println!("{name} RSS run, {} ns", sample(name == "K"));
        return;
    }
    println!("strict authorize x200000, Rust ns,K ns");
    for i in 0..6 {
        let a = sample(i % 2 == 1);
        let b = sample(i % 2 == 0);
        if i % 2 == 0 {
            println!("{a},{b}")
        } else {
            println!("{b},{a}")
        }
    }
}

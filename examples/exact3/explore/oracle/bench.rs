use exact_model::{fixtures::Fixture, *};
use std::{hint::black_box, time::Instant};
#[path = "adapter/pack.rs"]
mod pack;
mod k {
    include!(env!("K_BINDINGS"));
}
include!("adapter/serve.rs");
include!(env!("BENCH_ALPHABET"));
fn main() {
    let app = Fixture::Subscription;
    let mut model = app.model();
    for command in app.setup() {
        model.step(command);
    }
    let o = model.observe();
    let side = std::env::args().nth(1);
    let expected = if side.as_deref() == Some("K") {
        alphabet(&o, app)
    } else {
        exact_explore::alphabet(&o, app)
    };
    if side.is_none() {
        assert_eq!(alphabet(&o, app), expected);
    }
    let sample = |k: bool| {
        let start = Instant::now();
        let mut count = 0;
        for _ in 0..20000 {
            let commands = if k {
                alphabet(black_box(&o), black_box(app))
            } else {
                exact_explore::alphabet(black_box(&o), black_box(app))
            };
            count += black_box(commands).len();
        }
        assert_eq!(count, 20000 * expected.len());
        start.elapsed().as_nanos()
    };
    if let Some(name) = side {
        println!("{name} RSS run, {} ns", sample(name == "K"));
        return;
    }
    println!("subscription alphabet x20000, Rust ns,K ns");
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

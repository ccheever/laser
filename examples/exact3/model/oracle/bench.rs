use exact_model::{fixtures::Fixture, *};
use std::{hint::black_box, time::Instant};
include!(concat!(env!("S"), "/abi/model.rs"));
fn rust(data: &str) -> String {
    let schedule = Schedule::from_text(data).unwrap();
    let mut model = Fixture::from_id(schedule.scenario).unwrap().model();
    for command in schedule.commands {
        black_box(model.step(command));
    }
    trace_text(&model.records())
}
fn k(data: &str) -> String {
    let mut words = vec![0; 4096];
    let mut out = vec![0; 2048];
    let count = model_run(&mut words, data.as_bytes(), &mut out, 0, 100, 0).unwrap();
    assert_eq!(count >> 32, 0);
    out.truncate(count as usize);
    String::from_utf8(out).unwrap()
}
fn main() {
    let data = include_str!(concat!(env!("R"), "/golden/mutation.schedule"));
    let expected = include_str!(concat!(env!("R"), "/golden/mutation.trace"));
    let f = if std::env::args().nth(1).unwrap() == "rust" {
        rust
    } else {
        k
    };
    assert_eq!(f(data), expected);
    let start = Instant::now();
    for _ in 0..2000 {
        assert_eq!(f(black_box(data)), expected);
    }
    println!("{}", start.elapsed().as_nanos());
}

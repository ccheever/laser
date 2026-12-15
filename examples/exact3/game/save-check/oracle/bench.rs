#[path = "adapter/lib.rs"]
mod adapter;
use exact_game_core::*;
use std::hint::black_box;
struct Build;
impl Game for Build {
    type Args = u32;
    fn registration() -> Registration {
        Registration::new()
    }
    fn setup(_: &mut World, _: &u32) {}
    fn tick(_: &mut World, _: &Input, _: &u32) {}
}
fn main() {
    let k = std::env::args().nth(1).unwrap() == "K";
    let sim = Sim::new::<Build>(14, 1, Identity::default()).unwrap();
    let bytes = sim.save();
    let report = Sim::load_reported::<Build>(&bytes).unwrap().1;
    let hash = sim.hash();
    let rust = [exact_game_save_check::Fixture {
        save: &bytes,
        report: report.clone(),
        drive: |_| {},
        hash,
    }];
    let port = [adapter::Fixture {
        save: &bytes,
        report,
        drive: |_| {},
        hash,
    }];
    let start = std::time::Instant::now();
    let mut n = 0;
    for _ in 0..1000 {
        if k {
            adapter::check::<Build>(black_box(&port), None)
        } else {
            exact_game_save_check::check::<Build>(black_box(&rust), None)
        }
        .unwrap();
        n += 1;
    }
    println!("{} {n}", start.elapsed().as_nanos());
}

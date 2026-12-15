mod k {
    include!(env!("APP_BINDINGS"));
}
use exact_data_seam::Value;
use std::{hint::black_box, time::Instant};
include!("adapter/wire.rs");
fn main() {
    let arg = Value::list(vec![Value::record(vec![
        Value::Unit,
        Value::Unit,
        Value::Unit,
        Value::Unit,
        Value::Number(1200000.),
    ])]);
    let rust = || caltrain_data::map::train_progress(black_box(&arg), 600000.).unwrap();
    let mut encoded = Vec::new();
    encode(&arg, &mut encoded);
    let laser = || k::ct_progress_of(black_box(&encoded), 600000.).unwrap();
    assert_eq!(rust(), laser());
    for i in 0..10 {
        let mut pair = [0; 2];
        for j in 0..2 {
            let arm = (i + j) % 2;
            let t = Instant::now();
            if arm == 0 {
                for _ in 0..10000 {
                    black_box(rust());
                }
            } else {
                for _ in 0..10000 {
                    black_box(laser());
                }
            }
            pair[arm] = t.elapsed().as_nanos();
        }
        println!("{i},{},{}", pair[0], pair[1]);
    }
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        println!(
            "{}",
            status
                .lines()
                .find(|l| l.starts_with("VmHWM"))
                .unwrap_or("")
        );
    }
}

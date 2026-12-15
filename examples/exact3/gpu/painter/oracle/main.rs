extern crate exact_gpu_painter as painter_types;
include!(concat!(env!("S"), "/private.rs"));
mod geometry;
#[path = "adapter/pack.rs"]
mod pack;
use CompositeOp::*;
use exact_gpu_painter::Color;
use exact_gpu_painter::*;
use std::hint::black_box;
use std::time::Instant;

include!(concat!(env!("S"), "/ops.rs"));
include!(concat!(env!("S"), "/abi/painter.rs"));

fn sweep(k: bool) -> (u128, u32) {
    let now = Instant::now();
    let mut count = 0;
    for _ in 0..50000 {
        for &op in OPS {
            let op = black_box(op);
            let result = if k {
                gp_unbounded(op as u32).unwrap()
            } else {
                op.unbounded()
            };
            count += u32::from(result);
        }
    }
    (now.elapsed().as_nanos(), count)
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("geometry") {
        geometry::harvest();
        return;
    }
    if let Some(mode) = std::env::args().nth(1) {
        if mode == "rust_memory" || mode == "k_memory" {
            let (_, checksum) = sweep(mode == "k_memory");
            let status = std::fs::read_to_string("/proc/self/status").unwrap();
            let peak = status
                .lines()
                .find(|line| line.starts_with("VmHWM:"))
                .unwrap();
            println!(
                "{mode},{checksum},{}",
                peak.split_whitespace().nth(1).unwrap()
            );
            return;
        }
        println!("rust_ns,k_ns,control_rust_ns,checksum");
        for i in 0..10 {
            let a = sweep(i % 2 == 1);
            let b = sweep(i % 2 == 0);
            let c = sweep(false);
            assert_eq!(a.1, b.1);
            assert_eq!(a.1, c.1);
            let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
            if i > 0 {
                println!("{},{},{},{}", r.0, k.0, c.0, c.1)
            }
        }
        return;
    }
    for &op in OPS {
        println!(
            "op {} {} {}",
            op as u32,
            op.unbounded(),
            op.reads_destination()
        );
    }
}

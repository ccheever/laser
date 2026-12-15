// Measure the entire Rust-facing operation, including construction of the K loan.
use exact_plan::Plan;
use std::{hint::black_box, time::Instant};
include!(concat!(env!("CL_ABI"), "/cl.rs"));

fn reference(plan: &Plan) -> bool {
    exact_core_link::plan_uses_images(plan)
}
fn port(plan: &Plan) -> bool {
    let kinds: Vec<_> = plan.nodes.iter().map(|n| n.node_type).collect();
    ffi::cl_plan_uses_images(&kinds).unwrap()
}
fn time(plans: &[Plan], f: fn(&Plan) -> bool) -> (u128, usize) {
    let start = Instant::now();
    let mut count = 0;
    for _ in 0..2000 {
        for p in plans {
            count += black_box(f(black_box(p))) as usize;
        }
    }
    (start.elapsed().as_nanos(), count)
}
fn main() {
    let plans = std::env::args()
        .skip(1)
        .map(|p| Plan::decode(&std::fs::read(p).unwrap()).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(plans.len(), 15);
    if let Ok(arm) = std::env::var("CL_ARM") {
        let f: fn(&Plan) -> bool = match arm.as_str() {
            "rust" => reference,
            "k" => port,
            _ => unreachable!(),
        };
        println!("hits={}", time(&plans, f).1);
        return;
    }
    for p in &plans {
        assert_eq!(reference(p), port(p));
    }
    println!("pair,first,rust_ns,k_ns,hits,peak_k_loan_bytes");
    let peak = plans.iter().map(|p| p.nodes.len()).max().unwrap();
    for i in 0..9 {
        let (a, b) = if i % 2 == 0 {
            (time(&plans, reference), time(&plans, port))
        } else {
            let b = time(&plans, port);
            (time(&plans, reference), b)
        };
        assert_eq!(a.1, b.1);
        println!(
            "{i},{},{},{},{},{peak}",
            if i % 2 == 0 { "rust" } else { "k" },
            a.0,
            b.0,
            a.1
        );
    }
}

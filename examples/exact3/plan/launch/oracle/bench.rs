include!(env!("BENCH_BINDINGS"));
use exact_plan::launch_set::LaunchSet;
use exact_plan::Plan;
use std::hint::black_box;
use std::time::Instant;

fn rust(data: &[u8], reps: u32) -> u32 {
    let plan = Plan::decode(data).unwrap();
    let mut s = 0u32;
    for _ in 0..reps {
        let set = LaunchSet::<String>::derive(black_box(&plan));
        s = s.wrapping_add(set.visits[1]).wrapping_add(set.rows.len() as u32).wrapping_add(set.refused.len() as u32);
    }
    s
}

fn k(data: &[u8], reps: u32) -> u32 {
    plan_launch_bench(black_box(data), reps).unwrap()
}

fn time(f: &dyn Fn(&[u8], u32) -> u32, data: &[u8], reps: u32) -> (f64, u32) {
    let t = Instant::now();
    let s = f(data, reps);
    (t.elapsed().as_nanos() as f64 / reps as f64, s)
}

fn median(v: &mut Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn main() {
    let reps: u32 = std::env::args().nth(1).map_or(2000, |s| s.parse().unwrap());
    let rounds: usize = std::env::args().nth(2).map_or(11, |s| s.parse().unwrap());
    for w in ["W1", "W2", "W3"] {
        let data = std::fs::read(format!("{w}.plan")).unwrap();
        let reps = if w == "W2" { reps / 20 } else { reps };
        let (_, a) = time(&k, &data, 10);
        let (_, b) = time(&rust, &data, 10);
        assert_eq!(a, b, "{w}: checksums differ");
        let (mut ks, mut rs, mut ratio, mut aa) = (vec![], vec![], vec![], vec![]);
        for round in 0..rounds {
            let (kt, rt, k2);
            if round % 2 == 0 {
                kt = time(&k, &data, reps).0;
                rt = time(&rust, &data, reps).0;
                k2 = time(&k, &data, reps).0;
            } else {
                rt = time(&rust, &data, reps).0;
                kt = time(&k, &data, reps).0;
                k2 = time(&k, &data, reps).0;
            }
            ks.push(kt);
            rs.push(rt);
            ratio.push(kt / rt);
            aa.push(k2 / kt);
            println!("raw {w} round={round} k_ns={kt:.0} rust_ns={rt:.0} k_again_ns={k2:.0}");
        }
        let (rmin, rmax) = (ratio.iter().cloned().fold(f64::MAX, f64::min), ratio.iter().cloned().fold(0.0, f64::max));
        let (amin, amax) = (aa.iter().cloned().fold(f64::MAX, f64::min), aa.iter().cloned().fold(0.0, f64::max));
        println!("{w} reps={reps} K median {:.0} ns  Rust median {:.0} ns  K/Rust median {:.3} [{rmin:.3}, {rmax:.3}]  A/A [{amin:.3}, {amax:.3}]",
                 median(&mut ks), median(&mut rs), median(&mut ratio));
    }
}

use exact_js_admit::*;
use std::{hint::black_box, time::Instant};
mod k { include!(concat!(env!("TMPDIR"), "/thin/slice.rs")); }
fn main() {
    let cases: Vec<_> = ["", "window", "function f(){window}", "window; function f(){window; Date}"]
        .iter().map(|src| admit_source(src, ModuleOrigin::NodeModules, Default::default())).collect();
    for r in &cases {
        assert_eq!(r.passed(), k::ja_passed(r.findings.len() as u32, r.admitted_traps.len() as u32).unwrap());
        assert_eq!(r.passed_after_trap_rewrite(), k::ja_passed_after_trap_rewrite(r.findings.len() as u32).unwrap());
    }
    for pass in 0..6 {
        let mut ns = [0;3];
        for j in 0..3 {
            let arm = (pass+j)%3;
            let t = Instant::now();
            for i in 0..500000 {
                let r = black_box(&cases[i%4]);
                black_box(if arm == 1 {
                    k::ja_passed(r.findings.len() as u32,r.admitted_traps.len() as u32).unwrap()
                } else {r.passed()});
            }
            ns[arm] = t.elapsed().as_nanos();
        }
        println!("{ns:?}");
    }
}

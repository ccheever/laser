use exact_js_admit::*;
use std::{hint::black_box, time::Instant};
fn main() {
    let source = "export function snap() { return { window, ok: 1 }; }";
    let run = || {
        admit_and_rewrite_traps(
            black_box(source),
            ModuleOrigin::NodeModules,
            GrantedCapabilities::default(),
        )
        .unwrap()
    };
    let (text, report) = run();
    assert_eq!(report.admitted_traps.len(), 1);
    assert_eq!(text,"export function snap() { return { window: (()=>{throw new ExactForbiddenGlobalError(\"window\");})(), ok: 1 }; }");
    let t = Instant::now();
    for _ in 0..20000 {
        black_box(run());
    }
    println!("{}", t.elapsed().as_nanos());
}

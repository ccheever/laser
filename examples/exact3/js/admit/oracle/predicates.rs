use exact_js_admit::*;

mod k {
    include!(concat!(env!("TMPDIR"), "/thin/slice.rs"));
}
fn main() {
    let cases: Vec<_> = [
        "",
        "window",
        "function f(){window}",
        "window; function f(){window; Date}",
    ]
    .iter()
    .map(|src| admit_source(src, ModuleOrigin::NodeModules, Default::default()))
    .collect();
    for r in &cases {
        assert_eq!(
            r.passed(),
            k::ja_passed(r.findings.len() as u32, r.admitted_traps.len() as u32).unwrap()
        );
        assert_eq!(
            r.passed_after_trap_rewrite(),
            k::ja_passed_after_trap_rewrite(r.findings.len() as u32).unwrap()
        );
    }
    println!("{} reports matched both predicates", cases.len());
}

// Compile the original module unmodified beside the live adapter. Compare
// public diagnostics, occurrence spans and order with the same Checked job.
pub use contract_lower::LowerError;
#[path="abi/content.rs"]
pub mod wc_ffi;
mod wc;
mod count_bounds;
mod original;
include!("cases.inc");

use std::sync::atomic::{AtomicUsize,Ordering};
static DROP_REPLY:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
static SKIP:AtomicUsize=AtomicUsize::new(0);
static PLANS:AtomicUsize=AtomicUsize::new(0);
static VISITS:AtomicUsize=AtomicUsize::new(0);
fn main(){
    if std::env::args().any(|s|s=="--bounds"){ count_bounds::check();return }
    DROP_REPLY.store(std::env::args().any(|s|s=="--replace-reply"),Ordering::Relaxed);
    for (i,flag) in ["--skip-walk","--skip-type","--skip-sites"].iter().enumerate(){
        if std::env::args().any(|s|s==*flag){SKIP.store(i+1,Ordering::Relaxed);}
    }
    let substitute=std::env::args().any(|s|s=="--substitute-rust");
    let base=contract_syntax::parse("component App:\n  view:\n    text \"x\"\n").unwrap();
    let mut c=contract_types::check(&base,contract_lower::tags::style).unwrap();
    let mut state=813u32;
    let mut refusals=0usize;
    let mut cases=0usize;
    for i in 0..1_000_000u32{
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        let seed=if i<2048{i}else{state};
        count_sample(&mut c,seed);
        let want=original::count_plural(&c);
        let plans=PLANS.load(Ordering::Relaxed);
        let visits=VISITS.load(Ordering::Relaxed);
        let got=if substitute{want.clone()}else{wc::evaluate(wc::Tree::counts(&c),21)};
        assert!(PLANS.load(Ordering::Relaxed)>plans && VISITS.load(Ordering::Relaxed)>visits,
            "count adapter bypassed K at seed {seed}");
        assert_eq!(got,want,"first differing count job {i} seed={seed}");
        cases+=1;
        refusals+=got.len();
    }
    println!("{cases} {refusals}");
}

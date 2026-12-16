// Prepare identical checked jobs once, outside all three clocks. Include
// syntax projection, type calls, allocation and result publication in K.
pub use contract_lower::LowerError;
#[path="../abi/content.rs"]
pub mod wc_ffi;
mod wc;
mod original;
mod count_bounds;
include!("cases.inc");

fn main(){
    use std::hint::black_box;
    let only=std::env::args().nth(1);
    if only.as_deref()==Some("bounds"){
        count_bounds::check();
        return
    }
    let file=contract_syntax::parse("component App:\n  view:\n    text \"x\"\n").unwrap();
    let jobs:Vec<_>=(0..2048).map(|seed|{
        let mut c=contract_types::check(&file,contract_lower::tags::style).unwrap();
        count_sample(&mut c,seed);
        c
    }).collect();
    let run=|k:bool|{
        let mut hits=0;
        for _ in 0..8{
            for c in &jobs{
                let c=black_box(c);
                let errors=if k{wc::evaluate(wc::Tree::counts(c),21)}else{original::count_plural(c)};
                hits+=black_box(errors).len();
            }
        }
        hits
    };
    if let Some(arm)=only{
        assert!(arm=="Rust" || arm=="K");
        println!("{}",run(arm=="K"));
        return
    }
    for c in &jobs{
        assert_eq!(original::count_plural(c),wc::evaluate(wc::Tree::counts(c),21));
    }
    let expected=run(false);
    assert_eq!(run(true),expected);
    for i in 0..11{
        let mut order=["Rust","K","RustRepeat"];
        if i%2!=0{order.swap(0,1);}
        for name in order{
            let begin=std::time::Instant::now();
            let hits=run(name=="K");
            let ns=begin.elapsed().as_nanos();
            assert_eq!(hits,expected);
            println!("{i} {name} {} {ns} {hits}",jobs.len()*8);
        }
    }
}

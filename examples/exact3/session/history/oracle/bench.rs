// Compile Cargo's real private module with the same imports as state.rs.
use exact_session::api;
use std::{hint::black_box, time::Instant};
#[allow(dead_code)]
#[path = "../src/state/between.rs"]
mod between;
use between::Between;
include!(env!("HISTORY_ABI"));

fn main() {
    use api::Op;
    let rows = [
        Between::Call { op: Op::TakeRevision, edit: None, source: None },
        Between::Resize(Op::Resize(exact_engine_api::DEFAULT_VIEWPORT), None),
        Between::ResetPresentation,
        Between::Call { op: Op::TakeRevision, edit: Some("draft".into()), source: None },
    ];
    let mapped = [0,1,2,0].map(|tag|ses_between_new(0,tag,1,0,0,0).unwrap());
    let k = std::env::args().nth(1).unwrap()=="k";
    let mut count=0u64;
    let start=Instant::now();
    for _ in 0..250_000 {
        if k {
            for entry in black_box(&mapped) {
                count += u64::from(black_box(ses_between_call(entry).unwrap()!=0));
            }
        } else {
            for entry in black_box(&rows) {
                count += u64::from(black_box(entry.call().is_some()));
            }
        }
    }
    let ns=start.elapsed().as_nanos();
    assert_eq!(count,750_000);
    println!("{ns} {count} {}",if k {size_of_val(&mapped)} else {size_of_val(&rows)});
}

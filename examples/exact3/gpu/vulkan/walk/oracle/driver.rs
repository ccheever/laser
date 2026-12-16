// Inserted in a second copy of the driver's test immediately after idle.
// Its original test still runs verbatim. Observe the same real ledger
// before the deliberately premature destroy and after the matching wait.
let fence = finished.raw;
let ledger = cx.ledger.borrow();
let queued = &ledger.presents[&fence];
assert_eq!(queued.chain, chain.handle().as_raw());
assert_eq!(queued.image, image);
assert_eq!(queued.semaphore, ready.raw);
assert!(ledger.covered(chain.handle()));
let input = [
    shown.is_err() as u64,
    shown.err().unwrap_or_default().as_raw() as u32 as u64,
    given.is_some() as u64,
    0, 0,
];
let mut q = input;
let status = bridge::gv_present_queued(&mut q).unwrap();
assert_eq!(status, 0);
let pending = u64::from(!queued.signalled);
let held = u64::from(ledger.acquired.contains(&(queued.chain, image)));
assert_eq!(q[4], held);
let expected = [input[0], input[1], input[2], pending, held];
println!(r#"walk-driver ["gv_present_queued",{input:?},{expected:?},0]"#);
drop(ledger);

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
let mut q = [0u64, 0, 1, 0, 0];
let status = bridge::gv_present_queued(&mut q).unwrap();
assert_eq!(status, 0);
let pending = u64::from(!queued.signalled);
assert_eq!(q[4], u64::from(ledger.acquired.contains(&(queued.chain, image))));
drop(ledger);

// Compiled twice, with the original private types and with the K adapter.
pub fn queue_trace() -> Vec<(usize, u8, Vec<u8>)> {
    use net_rt::{BudgetGuard, LatestBinarySlot};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    let mut trace = Vec::new();
    for used in [0, 1, 4, usize::MAX - 2, usize::MAX] {
        let counter = Arc::new(AtomicUsize::new(used));
        for n in [0, 1, 2, 4, 5, usize::MAX] {
            for max in [0, 4, usize::MAX] {
                let g = BudgetGuard::try_reserve(&counter, max, n);
                trace.push((
                    counter.load(Ordering::Relaxed),
                    u8::from(g.is_some()),
                    vec![],
                ));
                drop(g);
                assert_eq!(counter.load(Ordering::Relaxed), used);
            }
        }
    }
    let counter = Arc::new(AtomicUsize::new(0));
    let mut seed = 0x95313be8u32;
    for limit in [0, 1, 7, 18, 30, 4096] {
        let mut slots = [
            LatestBinarySlot::new(counter.clone(), limit),
            LatestBinarySlot::new(counter.clone(), limit),
        ];
        let mut guard = None;
        for i in 0..2048 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let ix = ((seed >> 8) & 1) as usize;
            let len = (seed >> 27) as usize;
            let mut data = Vec::new();
            let kind = match (seed >> 13) & 15 {
                0 => {
                    slots[ix] = LatestBinarySlot::new(counter.clone(), limit);
                    0
                }
                1 => {
                    guard = BudgetGuard::try_reserve(&counter, limit, len);
                    if guard.is_some() { 1 } else { 2 }
                }
                2 => {
                    drop(guard.take());
                    3
                }
                3..=6 => match slots[ix].take() {
                    Some(v) => {
                        data = v;
                        4
                    }
                    None => 5,
                },
                _ => match slots[ix].put(vec![i as u8; len]) {
                    Ok(false) => 6,
                    Ok(true) => 7,
                    Err(()) => 8,
                },
            };
            trace.push((counter.load(Ordering::Relaxed), kind, data));
        }
        drop((slots, guard));
        assert_eq!(counter.load(Ordering::Relaxed), 0);
    }
    trace
}

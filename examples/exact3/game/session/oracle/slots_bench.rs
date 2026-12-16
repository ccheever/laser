// Paired timing of the view index: the pinned views.rs ViewIndex (release
// path, pasted unchanged by oracle/slots.py) against the K owner GsViewSlots
// through its generated Rust binding. Both receive the same operations.
//
// Workload per sample, for n views: build the index; 64 frames, each looking
// up every id, marking a quarter of the slots dirty, visiting the dirty list
// and settling; then n/2 removals from the middle with a re-attachment each.
// Rotations alternate the arm order; a repeated Rust arm is the noise control.

mod views {
    pub struct ViewId(pub u32);
    impl Clone for ViewId { fn clone(&self) -> Self { ViewId(self.0) } }
    impl Copy for ViewId {}
    impl PartialEq for ViewId { fn eq(&self, o: &Self) -> bool { self.0 == o.0 } }
    impl Eq for ViewId {}
    impl std::hash::Hash for ViewId { fn hash<H: std::hash::Hasher>(&self, h: &mut H) { self.0.hash(h) } }
    pub struct View(pub u32);
    impl View { pub fn id(&self) -> ViewId { ViewId(self.0) } }
    #[allow(unused_imports)]
    use std::collections::HashMap;
    #[allow(unused_imports)]
    use std::hash::{Hash, Hasher};
    include!(concat!(env!("SLOTS_WORK"), "/reference.rs"));
    pub fn fresh(first: u32, second: u32) -> Box<dyn ViewSlots> {
        Box::new(ViewIndex {
            slots: HashMap::from([(ViewKey::new(ViewId(first)), 0), (ViewKey::new(ViewId(second)), 1)]),
            dirty_at: vec![None; 2],
            ..ViewIndex::default()
        })
    }
    pub fn key(id: u32) -> ViewKey { ViewKey::new(ViewId(id)) }
    pub fn id(id: u32) -> ViewId { ViewId(id) }
}
#[allow(dead_code)]
mod k {
    include!(concat!(env!("SLOTS_WORK"), "/abi/slots.rs"));
}
use std::hint::black_box;
use std::time::Instant;

fn ids(n: u32) -> Vec<u32> {
    (0..n).map(|i| u32::MAX - 1024 * i).collect()
}

fn rust(n: u32) -> u64 {
    let mut order = ids(n);
    let mut index = views::fresh(order[0], order[1]);
    for (at, &id) in order.iter().enumerate().skip(2) {
        index.insert(views::id(id), at);
    }
    let mut sum = 0u64;
    for epoch in 1..=64u64 {
        for &id in &order {
            sum += index.get(&views::key(id)).unwrap() as u64;
        }
        for at in (0..n as usize).step_by(4) {
            index.dirty((at + epoch as usize) % n as usize);
        }
        if let Some(dirty) = index.dirty_views(epoch - 1) {
            sum += dirty.iter().map(|&d| d as u64).sum::<u64>();
        }
        index.settle(Some(epoch));
    }
    // The session's own views, which it lends to a removal.
    let mut views: Vec<_> = order.iter().map(|&v| views::View(v)).collect();
    let mut next = n;
    for _ in 0..n / 2 {
        let at = order.len() / 2;
        let id = order.swap_remove(at);
        views.swap_remove(at);
        index.remove(views::id(id), at, &views);
        let fresh = u32::MAX - 1024 * next;
        next += 1;
        index.insert(views::id(fresh), order.len());
        order.push(fresh);
        views.push(views::View(fresh));
    }
    sum
}

fn k(n: u32) -> u64 {
    let mut order = ids(n);
    let mut s = k::host::Session::new(1).unwrap();
    s.create(0).unwrap();
    for (at, &id) in order.iter().enumerate() {
        assert!(s.insert(0, id, at as u32).unwrap());
    }
    let mut sum = 0u64;
    for epoch in 1..=64u64 {
        for &id in &order {
            sum += (s.find(0, id).unwrap() & 0xffff_ffff) - 1;
        }
        for at in (0..n).step_by(4) {
            assert!(s.mark(0, (at + epoch as u32) % n).unwrap());
        }
        let count = s.dirty_count(0, epoch - 1).unwrap();
        if count != u32::MAX {
            for i in 0..count {
                sum += s.dirty_slot(0, i).unwrap() as u64;
            }
        }
        assert!(s.settle(0, 1, epoch).unwrap());
    }
    let mut next = n;
    for _ in 0..n / 2 {
        let at = order.len() / 2;
        let id = order.swap_remove(at);
        assert!(s.remove(0, id, at as u32).unwrap());
        let fresh = u32::MAX - 1024 * next;
        next += 1;
        assert!(s.insert(0, fresh, order.len() as u32).unwrap());
        order.push(fresh);
    }
    sum
}

fn time(f: fn(u32) -> u64, n: u32, reps: u32) -> f64 {
    let start = Instant::now();
    let mut sum = 0;
    for _ in 0..reps {
        sum += f(black_box(n));
    }
    black_box(sum);
    start.elapsed().as_nanos() as f64 / reps as f64
}

fn main() {
    println!("views,rotation,rust_ns,k_ns,rust_again_ns");
    for (n, reps) in [(2u32, 4000u32), (8, 2000), (64, 200)] {
        assert_eq!(rust(n), k(n), "the arms compute the same sums");
        for _ in 0..2 {
            time(rust, n, reps);
            time(k, n, reps);
        }
        for rotation in 0..15 {
            let (a, b, c) = if rotation % 2 == 0 {
                let a = time(rust, n, reps);
                let b = time(k, n, reps);
                (a, b, time(rust, n, reps))
            } else {
                let b = time(k, n, reps);
                let a = time(rust, n, reps);
                (a, b, time(rust, n, reps))
            };
            println!("{n},{rotation},{a:.0},{b:.0},{c:.0}");
        }
    }
}

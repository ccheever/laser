// Differential replay of the view index. `views.rs` text from `ViewKey` to the
// `Session` impl is pasted unchanged into `mod views` by oracle/slots.py, so the
// reference is the pinned Rust. The K owner GsViewSlots is linked beside it.
// Every operation sequence a Session can issue runs on both; after each step the
// slot of every id, the dirty list, the rewrite and visit counters must agree.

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
    #[allow(unused_imports)]
    use std::{cell::Cell, rc::Rc};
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
include!(concat!(env!("SLOTS_WORK"), "/abi/slots.rs"));

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
}

fn agree(rust: &dyn views::ViewSlots, k: &mut host::Session, ids: &[u32], epoch: u64, absent: &[u32], most: &mut u64) {
    assert_eq!(k.count(0).unwrap() as usize, ids.len());
    for (slot, &id) in ids.iter().enumerate() {
        assert_eq!(rust.get(&views::key(id)), Some(slot));
        let found = k.find(0, id).unwrap();
        assert_eq!((found & 0xffff_ffff) as usize, slot + 1, "slot of {id}");
        *most = (*most).max(found >> 32);
        assert_eq!(k.id_at(0, slot as u32).unwrap(), id);
    }
    for &id in absent {
        assert_eq!(rust.get(&views::key(id)), None);
        assert_eq!(k.find(0, id).unwrap() & 0xffff_ffff, 0);
    }
    for e in [epoch, epoch + 1] {
        let want = rust.dirty_views(e).map(|d| d.to_vec());
        let n = k.dirty_count(0, e).unwrap();
        let got = (n != u32::MAX).then(|| (0..n).map(|i| k.dirty_slot(0, i).unwrap() as usize).collect::<Vec<_>>());
        assert_eq!(want, got, "dirty list at epoch {e}");
    }
    assert_eq!(rust.rewrites() as u64, k.rewrites(0).unwrap());
    assert_eq!(rust.dirty_visits() as u64, k.dirty_visits(0).unwrap());
    assert_eq!(rust.shifts(), k.shifts(0).unwrap());
}

fn run(seed: u64, mode: u32, steps: usize, pool: u32) -> (usize, u64) {
    let mut r = Rng(seed | 1);
    let spread = |r: &mut Rng| -> u32 {
        match r.below(3) {
            0 => r.next() as u32,
            1 => u32::MAX - 1024 * (r.below(pool as usize) as u32),
            _ => r.below(pool as usize) as u32,
        }
    };
    let mut ids: Vec<u32> = Vec::new();
    while ids.len() < 2 {
        let id = spread(&mut r);
        if !ids.contains(&id) { ids.push(id); }
    }
    let mut rust = views::fresh(ids[0], ids[1]);
    let mut k = host::Session::new(1).unwrap();
    k.create(0).unwrap();
    assert!(k.insert(0, ids[0], 0).unwrap() && k.insert(0, ids[1], 1).unwrap());
    if mode == 1 { rust.seed_shifts(); assert!(k.seed_shifts(0).unwrap()); }
    if mode == 2 { rust.seed_dirty_scan(); assert!(k.seed_scan(0).unwrap()); }
    let mut gone: Vec<u32> = Vec::new();
    let mut epoch = 0u64;
    let mut most = 0u64;
    let mut ops = 0;
    for _ in 0..steps {
        match r.below(10) {
            0 | 1 => {
                let id = spread(&mut r);
                if ids.contains(&id) {
                    // A Session refuses an attached id before it reaches the index.
                    assert!(!k.insert(0, id, ids.len() as u32).unwrap());
                    continue;
                }
                rust.insert(views::id(id), ids.len());
                assert!(k.insert(0, id, ids.len() as u32).unwrap());
                ids.push(id);
                gone.retain(|&g| g != id);
            }
            2 | 3 if ids.len() > 2 => {
                let at = r.below(ids.len());
                let id = ids[at];
                if rust.shifts() { ids.remove(at); } else { ids.swap_remove(at); }
                let left: Vec<_> = ids.iter().map(|&v| views::View(v)).collect();
                rust.remove(views::id(id), at, &left);
                assert!(k.remove(0, id, at as u32).unwrap());
                gone.push(id);
            }
            4 | 5 | 6 => {
                let at = r.below(ids.len());
                rust.dirty(at);
                assert!(k.mark(0, at as u32).unwrap());
            }
            7 => {
                epoch += 1 + r.below(3) as u64;
                rust.settle(Some(epoch));
                assert!(k.settle(0, 1, epoch).unwrap());
            }
            8 => {
                rust.invalidate();
                assert!(k.settle(0, 0, 0).unwrap());
            }
            _ => {
                // Refusals leave the index unchanged.
                let at = ids.len() as u32 + r.below(3) as u32;
                assert!(!k.mark(0, at).unwrap());
                assert!(!k.remove(0, ids[0], 1 + r.below(ids.len() - 1) as u32).unwrap());
                assert!(!k.insert(0, spread(&mut r), ids.len() as u32 + 1).unwrap());
                // A slot past the end names no view: no read, no removal.
                let past = ids.len() as u32 + r.below(2) as u32;
                assert_eq!(k.id_at(0, past).unwrap(), u32::MAX);
                assert!(!k.remove(0, ids[ids.len() - 1], past).unwrap());
            }
        }
        ops += 1;
        agree(rust.as_ref(), &mut k, &ids, epoch, &gone, &mut most);
    }
    (ops, most)
}

fn main() {
    let mut total = 0;
    let mut most = 0;
    for seed in 1..=600u64 {
        let mode = (seed % 3) as u32;
        let pool = [4u32, 16, 70, 300][(seed / 3 % 4) as usize];
        let (ops, worst) = run(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15), mode, 400, pool);
        total += ops;
        most = most.max(worst);
    }
    // The session's resize lookup bound is four key comparisons; it is
    // checked for 8 and 64 views. Larger tables report their worst case.
    let mut large = String::new();
    for count in [8u32, 64, 1024, 4096] {
        let mut k = host::Session::new(1).unwrap();
        k.create(0).unwrap();
        for i in 0..count { assert!(k.insert(0, u32::MAX - 1024 * i, i).unwrap()); }
        let (mut worst, mut sum) = (0, 0);
        for i in 0..count {
            let found = k.find(0, u32::MAX - 1024 * i).unwrap();
            assert_eq!(found & 0xffff_ffff, i as u64 + 1);
            worst = worst.max(found >> 32);
            sum += found >> 32;
        }
        if count <= 64 { assert!(worst <= 4, "{count} views: {worst} comparisons"); }
        large += &format!(" {count}:{worst}/{:.2}", sum as f64 / count as f64);
    }
    println!("slots: {total} steps agree; most comparisons {most}; worst/mean by views{large}");
}

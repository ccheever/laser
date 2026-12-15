use super::{k, r};
use r::PackKey;
use std::collections::BTreeMap;
struct Map {
    t: k::GDTree,
    slots: Vec<u64>,
}
impl Map {
    fn new(n: usize) -> Self {
        Self {
            t: k::gd_tree(n as u32).unwrap(),
            slots: vec![0; n * 6],
        }
    }
    fn op(&mut self, op: u32, key: u64, v: u64) -> Option<(u64, u64)> {
        let mut dst = [key];
        self.t = k::gd_op(&self.t, &mut self.slots, &mut dst, op, key, v).unwrap();
        self.t.found.then_some((dst[0], self.t.old))
    }
    fn pairs(&self, range: Option<(u64, u64)>) -> Vec<(u64, u64)> {
        let mut buf = vec![0; self.t.len as usize * 2];
        let (a, b) = range.unwrap_or_default();
        let result = k::gd_walk(&self.t, &self.slots, &mut buf, range.is_some(), a, b).unwrap();
        assert_eq!(result.code, 0);
        buf.chunks_exact(2)
            .take(result.old as usize)
            .map(|p| (p[0], p[1]))
            .collect()
    }
    fn drain(&mut self) -> Vec<(u64, u64)> {
        let mut buf = vec![0; self.t.len as usize * 2];
        self.t = k::gd_drain(&self.t, &self.slots, &mut buf).unwrap();
        assert_eq!(self.t.len, 0);
        buf.chunks_exact(2).map(|p| (p[0], p[1])).collect()
    }
}
fn key_of(kind: u32, w: u64) -> u64 {
    match kind {
        1 => ((w as i32) - 128).pack(),
        3 => u64::from_be_bytes(format!("{w:08}").as_bytes().try_into().unwrap()),
        4 => ((w / 11) << 32) | (w % 11),
        5 => match w % 3 {
            0 => 0,
            i => (i << 32) | (w / 3),
        },
        _ => w,
    }
}
fn mixed(seed: &mut u64, n: usize, kind: u32, packed: bool) {
    let mut a = Map::new(256);
    let mut set = Map::new(256);
    let mut m = BTreeMap::<u64, u64>::new();
    let mut s = BTreeMap::<u64, u64>::new();
    for i in 0..n {
        *seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let word = (*seed >> 24) & 255;
        let key = key_of(kind, word);
        let op = *seed as u8 % 10;
        fn pair((&k, &v): (&u64, &u64)) -> (u64, u64) {
            (k, v)
        }
        match op {
            0 | 1 => {
                assert_eq!(a.op(0, key, *seed).map(|p| p.1), m.insert(key, *seed));
                assert_eq!(set.op(0, key, 0).map(|p| p.1), s.insert(key, 0));
            }
            2 => {
                assert_eq!(a.op(1, key, 0).map(|p| p.1), m.remove(&key));
                assert_eq!(set.op(1, key, 0).map(|p| p.1), s.remove(&key));
            }
            3 if packed => {
                a.op(1, key, 0);
                m.remove(&key);
                assert_eq!(set.op(2, key, 0).is_some(), s.contains_key(&key));
            }
            3 => {
                assert_eq!(a.op(2, key, 0), m.get_key_value(&key).map(pair));
                assert_eq!(set.op(2, key, 0), s.get_key_value(&key).map(pair));
            }
            4 if packed => {
                assert_eq!(a.op(2, key, 0), m.get_key_value(&key).map(pair));
                if let Some(v) = m.get_mut(&key) {
                    *v = v.wrapping_add(1);
                    a.op(0, key, *v);
                }
            }
            4 => {
                assert_eq!(a.op(6, 0, 0), m.first_key_value().map(pair));
                assert_eq!(set.op(6, 0, 0), s.first_key_value().map(pair));
            }
            5 => {
                assert_eq!(a.op(3, key, 0), m.range(key..).next().map(pair));
                if packed {
                    let first = set.op(6, 0, 0);
                    assert_eq!(first, s.pop_first());
                    if let Some((k, _)) = first {
                        set.op(1, k, 0);
                    }
                } else {
                    assert_eq!(set.op(3, key, 0), s.range(key..).next().map(pair));
                }
            }
            6 => {
                assert_eq!(a.op(4, key, 0), m.range(..key).next_back().map(pair));
                if packed {
                    assert_eq!(a.op(6, 0, 0), m.first_key_value().map(pair));
                } else {
                    assert_eq!(set.op(4, key, 0), s.range(..key).next_back().map(pair));
                }
            }
            7 if !packed => {
                let h = key_of(kind, (word + 17).min(255));
                let (l, h) = (h.min(key), h.max(key));
                assert!(a
                    .pairs(Some((l, h)))
                    .into_iter()
                    .eq(m.range(l..h).map(pair)));
                assert!(set
                    .pairs(Some((l, h)))
                    .into_iter()
                    .eq(s.range(l..h).map(pair)));
            }
            7 if i % 31 == 0 => {
                for (k, v) in a.pairs(None) {
                    if v & 3 == *seed & 3 {
                        a.op(1, k, 0);
                    }
                }
                for (k, _) in set.pairs(None) {
                    if k & 3 == *seed & 3 {
                        set.op(1, k, 0);
                    }
                }
                m.retain(|_, v| *v & 3 != *seed & 3);
                s.retain(|k, _| *k & 3 != *seed & 3);
            }
            8 if !packed && i % 97 == 0 => {
                for (map, reference) in [(&mut a, &m), (&mut set, &s)] {
                    let d = map.drain();
                    assert!(d.iter().copied().eq(reference.iter().map(pair)));
                    for (k, v) in d {
                        map.op(0, k, v);
                    }
                }
            }
            8 if packed && i % 67 == 0 => {
                for (k, v) in a.pairs(None) {
                    a.op(0, k, v.wrapping_add(3));
                }
                for v in m.values_mut() {
                    *v = v.wrapping_add(3);
                }
            }
            9 if packed && i % 199 == 0 => {
                a = Map::new(256);
                set = Map::new(256);
                m.clear();
                s.clear();
            }
            _ => {}
        }
        assert!(a.pairs(None).into_iter().eq(m.iter().map(pair)));
        assert!(set.pairs(None).into_iter().eq(s.iter().map(pair)));
    }
}
#[test]
fn streams() {
    let mut seed = 0x243f6a8885a308d3;
    for i in 0..6 {
        mixed(&mut seed, if i < 4 { 16667 } else { 16666 }, i, false);
    }
    let mut seed = 0x517cc1b727220a95;
    for i in 0..3 {
        mixed(&mut seed, 2000, i, true);
    }
    let mut seed = 0x9e3779b97f4a7c15;
    for i in [3, 5] {
        mixed(&mut seed, 160, i, false);
    }
}
#[test]
fn work() {
    for n in [1000u32, 64000] {
        for signed in [false, true] {
            let key = |x: u32| {
                if signed {
                    (x as i32 - n as i32 / 2).pack()
                } else {
                    x.pack()
                }
            };
            let mut a = Map::new(n as usize);
            let mut reference = r::OrderedMap::new();
            for x in (0..n).map(|x| x * 37 % n) {
                a.op(0, key(x), x as u64 + 1);
                reference.insert(key(x), x as u64 + 1);
            }
            let before = a.t.comparisons;
            for x in [0, n / 2, n - 1] {
                assert_eq!(
                    a.op(2, key(x), 0).unwrap().1,
                    *reference.get(&key(x)).unwrap()
                );
            }
            assert!(a.t.comparisons - before <= 3 * (32 - n.leading_zeros()) as u64);
        }
        let mut a = Map::new(n as usize * 7);
        for k in 0..n {
            for part in 0..7 {
                a.op(0, (k, part).pack(), k as u64);
            }
        }
        let before = a.t.comparisons;
        let mid = (n / 2, 0).pack();
        assert_eq!(a.op(3, mid, 0).unwrap().0, mid);
        assert_eq!(a.op(4, mid, 0).unwrap().0, (n / 2 - 1, 6).pack());
        let mut dst = [0; 14];
        let w = k::gd_walk(&a.t, &a.slots, &mut dst, true, mid, (n / 2 + 1, 0).pack()).unwrap();
        assert!(dst.chunks(2).map(|p| p[0]).eq(mid..mid + 7));
        assert!(w.comparisons - before <= 3 * (32 - (n * 7).leading_zeros()) as u64 + 7);
    }
    for n in [1024u64, 8192] {
        let mut a = Map::new(n as usize);
        for k in (0..n).rev() {
            a.op(0, k, k);
        }
        let bound = n * n.ilog2() as u64;
        assert!(
            a.t.comparisons <= 3 * bound
                && a.t.moves <= 2 * bound
                && a.t.moves + a.t.comparisons <= 5 * bound
        );
    }
}
#[test]
fn limit_retry() {
    let mut a = Map::new(9);
    a.t = k::gd_tree(8).unwrap();
    let mut m = BTreeMap::new();
    for key in [
        40i32, 20, 60, 10, 30, 50, 70, 80, 45, 5, 30, -20, -70, 45, 5, 99, -40, 99, 1,
    ] {
        let q = key.unsigned_abs() as u64;
        if key < 0 {
            assert_eq!(a.op(1, q, 0).map(|p| p.1), m.remove(&q));
        } else if m.len() == 8 && !m.contains_key(&q) {
            let old = a.slots.clone();
            let moves = a.t.moves;
            a.op(0, q, q + 1);
            assert_eq!((a.t.code, a.t.moves), (12, moves));
            assert_eq!(old, a.slots);
        } else {
            assert_eq!(a.op(0, q, q + 1).map(|p| p.1), m.insert(q, q + 1));
        }
        assert!(a
            .pairs(None)
            .into_iter()
            .eq(m.iter().map(|(&k, &v)| (k, v))));
    }
}
#[test]
fn merges() {
    let mut a = Map::new(2);
    a.op(0, 2, 20);
    a.op(0, 4, 40);
    let arrivals: Vec<_> = [1, 1, 2, 2, 2, 3, 3, 5, 5]
        .into_iter()
        .enumerate()
        .flat_map(|(i, k)| [k, i as u64])
        .collect();
    let mut b = Map::new(5);
    let mut bounds = [0; 18];
    b.t = k::gd_merge(&a.t, &a.slots, &arrivals, &mut b.slots, &mut bounds).unwrap();
    for (p, q) in bounds.chunks(2).zip(arrivals.chunks(2)) {
        let get = |i: u32| (i != u32::MAX).then(|| a.slots[i as usize]);
        assert_eq!(get(p[0]), [2, 4].into_iter().filter(|k| *k < q[0]).last());
        assert_eq!(get(p[1]), [2, 4].into_iter().find(|k| *k >= q[0]));
    }
    assert_eq!(b.pairs(None), [(1, 1), (2, 4), (3, 6), (4, 40), (5, 8)]);
    for n in [128, 1024] {
        let mut held = Map::new(n + 8);
        for i in (0..n).rev() {
            held.op(0, i as u64, 2 * i as u64);
        }
        let mut spare = Map::new(n + 8);
        spare.t = k::gd_merge(&held.t, &held.slots, &[], &mut spare.slots, &mut []).unwrap();
        assert_eq!(held.pairs(None), spare.pairs(None));
        let moves = spare.t.moves;
        for i in n..n + 8 {
            spare.op(0, i as u64, i as u64);
        }
        assert!(spare.t.moves - moves <= 64);
        assert_eq!(spare.op(1, n as u64 / 2, 0).unwrap().1, n as u64);
    }
}

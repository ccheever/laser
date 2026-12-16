use std::collections::BTreeSet;
#[derive(Clone, Copy, PartialOrd, Ord, PartialEq, Eq)]
struct SlotId {
    slot: u32,
    generation: u32,
}
mod k {
    include!("abi/routes.rs");
}
mod stock {
    use super::*;
    // STOCK
}
mod adapter {
    use super::*;
    // ADAPTER
}
fn draw(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}
fn slot(s: &mut u64) -> SlotId {
    let v = draw(s);
    SlotId {
        slot: (v % 8) as u32,
        generation: (v >> 62) as u32,
    }
}
fn main() {
    selector::compare();
    let mut s = 1209;
    let a = stock::Covered::default();
    let b = adapter::Covered::default();
    let mut moved = vec![];
    let mut counts = [0; 5];
    for _ in 0..1_000_000 {
        match draw(&mut s) % 12 {
            0 => {
                a.clear();
                b.clear();
                counts[0] += 1;
            }
            1 => {
                a.forget();
                b.forget();
                counts[1] += 1;
            }
            2..=4 => moved = (0..draw(&mut s) % 6).map(|_| draw(&mut s)).collect(),
            _ => {}
        }
        let seat = (draw(&mut s) as u32)..(draw(&mut s) as u32);
        let mut read = false;
        let expected = a.seat(|| {
            read = true;
            seat.clone()
        });
        let known = b.interval(None);
        assert_eq!(known.is_none(), read);
        assert_eq!(known.or_else(|| b.interval(Some(seat))).unwrap(), expected);
        let path: Vec<_> = (0..draw(&mut s) % 7).map(|_| slot(&mut s)).collect();
        let words: Vec<_> = path.iter().copied().map(stock::number).collect();
        let cached = a.read(&moved, |items| {
            words.iter().any(|id| items.binary_search(id).is_ok())
        });
        assert_eq!(cached, b.query(&words, &moved, None));
        if cached.is_none() {
            if draw(&mut s) % 7 == 0 {
                counts[2] += 1;
                assert_eq!(b.query(&words, &moved, Some(None)), Some(true));
            } else {
                let fresh: Vec<_> = (0..draw(&mut s) % 15).map(|_| slot(&mut s)).collect();
                let set: BTreeSet<_> = fresh.iter().copied().collect();
                let mut slots: Vec<_> = fresh.into_iter().map(stock::number).collect();
                let n = k::ce_routes_mounts(&mut slots).unwrap();
                slots.truncate(n as usize);
                assert_eq!(slots.len(), set.len());
                a.hold(&moved, &set);
                let covered = path.iter().any(|at| set.contains(at));
                assert_eq!(b.query(&words, &moved, Some(Some(slots))), Some(covered));
                counts[3] += 1;
            }
        } else {
            counts[4] += 1;
        }
        assert_eq!(a.is_held(), b.is_held());
        let left = a.0.take();
        let right = b.0.take();
        assert_eq!(left.len(),right.0.count as usize);
        assert_eq!(left, right.1);
        a.0.set(left);
        b.0.set(right);
    }
    assert!(counts.iter().all(|n| *n != 0));
    for n in counts {
        print!("{n} ")
    }
}
mod selector {
    use super::{draw, k};
    // SELECTOR
    pub fn compare() {
        let mut s = 1209;
        let mut total = 0usize;
        let mut runs = 0;
        for i in 0..1_000_000 {
            runs += 1;
            let n = (draw(&mut s) % 25) as u32;
            let entries = input(&mut s, n);
            let start = (draw(&mut s) % 26) as u32;
            let end = (draw(&mut s) % 26) as u32;
            let selected = (i % 3 != 0).then_some(start..end);
            let expected = covered(entries.iter(), selected.as_ref());
            let mut answer = [0; 24];
            let got = k::ce_routes_covered(
                &flatten(&entries),
                selected.is_some(),
                start,
                end,
                &mut [0; 24][..n as usize],
                &mut [0; 24],
                &mut answer,
            )
            .unwrap() as usize;
            assert_eq!(expected, &answer[..got], "selector {i}");
            total += got;
        }
        assert!(total > 0);
        print!("{runs} {total} ");
    }
}

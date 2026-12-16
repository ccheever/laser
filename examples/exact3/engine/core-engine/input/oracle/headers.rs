// Differential model of PublicationState.covered_headers. The pinned engine
// keeps a BTreeSet<SlotId>: publish.rs replaces it and reports both
// differences, input_scroll.rs removes the covered slots on a scrolled
// node's leaf-to-root path, and lib.rs clears it. The K side is the
// lead's CeCoveredSlots over a lent capacity, driven by the input entries.
// Slots and generations are drawn from small ranges, zero included, so
// the same slot recurs under different generations.
#[path="abi/input.rs"]
#[allow(dead_code)]
mod k;
use std::collections::BTreeSet;

#[derive(Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Debug)]
struct SlotId { slot: u32, generation: u32 }
fn key(s: SlotId) -> u64 { (u64::from(s.generation) << 32) | u64::from(s.slot) }

fn main() {
    let mut random = 0x5eed_c0deu32;
    let mut next = || { random ^= random << 13; random ^= random >> 17; random ^= random << 5; random as usize };
    let mut model = BTreeSet::<SlotId>::new();
    let mut set = k::ce_input_headers_clear().unwrap();
    let mut slots = Vec::<u64>::new();
    let (mut published, mut changed, mut left, mut refused) = (0u64, 0u64, 0u64, 0u64);
    for step in 0..1_000_000u32 {
        let id = |r: usize| SlotId { slot: (r % 9) as u32, generation: ((r / 9) % 3) as u32 };
        match next() % 8 {
            0..=2 => {
                // publish.rs: the next covered set, in SlotId order.
                let next_set: BTreeSet<SlotId> = (0..next() % 6).map(|_| id(next())).collect();
                let gone: Vec<_> = model.difference(&next_set).copied().collect();
                let came: Vec<_> = next_set.difference(&model).copied().collect();
                let keys: Vec<u64> = next_set.iter().copied().map(key).collect();
                if slots.len() < keys.len() { slots.resize(keys.len(), 0); }
                let mut l = vec![0; set.count as usize];
                let mut j = vec![0; keys.len()];
                let code = k::ce_input_headers_replace(&mut set, &mut slots, &keys, &mut l, &mut j).unwrap();
                let want = if next_set != model { 2 } else { 1 };
                assert_eq!(code, want, "step {step}");
                if code == 2 {
                    assert_eq!(&l[..set.leaving as usize], &gone.iter().copied().map(key).collect::<Vec<_>>()[..], "step {step}");
                    assert_eq!(&j[..set.entering as usize], &came.iter().copied().map(key).collect::<Vec<_>>()[..], "step {step}");
                    changed += 1;
                }
                model = next_set;
                published += 1;
            }
            3..=5 => {
                // input_scroll.rs: walk only when the set is not empty.
                assert_eq!(k::ce_input_headers_walk(set).unwrap(), !model.is_empty(), "step {step}");
                let mut path = Vec::new();
                for _ in 0..next() % 7 {
                    let s = id(next());
                    if !path.iter().any(|p: &SlotId| p.slot == s.slot) { path.push(s); }
                }
                let leaving: Vec<SlotId> = path.iter().copied().filter(|s| model.contains(s)).collect();
                let keys: Vec<u64> = path.iter().copied().map(key).collect();
                let short = next() % 50 == 0 && !path.is_empty();
                let mut found = vec![0; if short { path.len() - 1 } else { path.len() }];
                let before = (set, slots.clone());
                let n = k::ce_input_headers_leave(&mut set, &mut slots, &keys, &mut found).unwrap();
                if short {
                    // A short loan refuses before any change.
                    assert_eq!(n, u32::MAX, "step {step}");
                    assert_eq!((set, slots.clone()), before, "step {step}");
                    refused += 1;
                } else {
                    let got: Vec<SlotId> = found[..n as usize].iter().map(|&i| path[i as usize]).collect();
                    assert_eq!(got, leaving, "step {step}");
                    for s in &leaving { model.remove(s); }
                    left += leaving.len() as u64;
                }
            }
            6 => {
                // An inconsistent set (count beyond the loan) refuses both edits.
                if set.count > 0 {
                    let mut short = slots[..set.count as usize - 1].to_vec();
                    let before = set;
                    let mut found = vec![0; 1];
                    assert_eq!(k::ce_input_headers_leave(&mut set, &mut short, &[key(id(0))], &mut found).unwrap(), u32::MAX);
                    let mut l = vec![0; set.count as usize];
                    assert_eq!(k::ce_input_headers_replace(&mut set, &mut short, &[], &mut l, &mut []).unwrap(), 0);
                    assert_eq!(set, before, "step {step}");
                    refused += 1;
                }
            }
            _ => {
                // lib.rs: a reopened router clears the set.
                if next() % 4 == 0 { set = k::ce_input_headers_clear().unwrap(); model.clear(); }
            }
        }
        assert_eq!(&slots[..set.count as usize], &model.iter().copied().map(key).collect::<Vec<_>>()[..], "step {step}");
    }
    assert!(changed > 0 && left > 0 && refused > 0, "{published} {changed} {left} {refused}");
    println!("1000000 {published} {changed} {left} {refused}");
}

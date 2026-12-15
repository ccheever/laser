use super::{emit, words};
use exact_collection_api::ordered::Map;
use std::ops::Bound::{Excluded, Included, Unbounded};

pub fn run() {
    // Same keys, edit schedule and bounds as ordered_tests.rs, encoded as
    // integer pairs. Keep the two traversal directions as separate answers.
    let mut map = Map::new();
    let mut edits = vec![];
    let mut answers = vec![];
    for n in 0..1024u32 {
        let k = ((n * 89 % 257) << 16) | (n * 37 % 17);
        edits.extend([1, k, n]);
        answers.push(map.insert(k, n).unwrap_or(u32::MAX));
        if n % 3 == 0 {
            edits.extend([2, k + 1, 0]);
            answers.push(map.remove(&(k + 1)).unwrap_or(u32::MAX));
        }
    }
    emit(50, &words(&edits), 0, &words(&answers));
    map.retain(|k, _| k & 65536 == 0);
    emit(51, &[], 0, &words(&[u32::try_from(map.len()).unwrap()]));
    for lo in [0, 30, 257] {
        for hi in [lo + 1, 258] {
            let a = lo << 16;
            let b = (hi << 16) | 16;
            for (m, bounds) in [
                (0, (Unbounded, Included(&b))),
                (1, (Included(&a), Excluded(&b))),
                (2, (Excluded(&a), Unbounded)),
            ] {
                for rev in [false, true] {
                    let entries = map.range(bounds);
                    let pairs: Vec<_> = if rev {
                        entries.rev().collect()
                    } else {
                        entries.collect()
                    };
                    let expected: Vec<_> = pairs.into_iter().flat_map(|(&k, &v)| [k, v]).collect();
                    emit(52, &words(&[m, a, b, rev as u32]), 0, &words(&expected));
                }
            }
        }
    }
    emit(
        52,
        &words(&[3, 0, 0, 0]),
        0,
        &words(
            &map.into_iter()
                .flat_map(|(a, b)| [a, b])
                .collect::<Vec<_>>(),
        ),
    );
    for size in [64u32, 512, 4096] {
        let mut map: Map<_, _> = (0..size).map(|n| (2 * n, n)).collect();
        let mut answers = vec![];
        for n in [1, size / 2, size - 2] {
            let lo = n * 2;
            let hi = lo + 4;
            answers.extend([
                *map.get(&lo).unwrap(),
                *map.get(&(lo + 1)).unwrap_or(&u32::MAX),
                u32::try_from(map.range((Included(&lo), Excluded(&hi))).count()).unwrap(),
            ]);
        }
        let patch = [1, size / 3, size / 2, size - 2].map(|n| 2 * n + 1);
        for k in patch {
            answers.push(map.insert(k, k).unwrap_or(u32::MAX));
        }
        for k in patch {
            answers.push(map.remove(&k).unwrap());
        }
        answers.push(u32::try_from(map.len()).unwrap());
        emit(53, &words(&[size]), 0, &words(&answers));
    }
}

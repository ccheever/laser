// The reference uses the same VecDeque operations as core/src/content.rs.
// Row slices cannot be lent mutably from a local K FixedArray. Exercise
// writes through the generated native ABI, including in the sample.
include!(env!("CONTENT_ABI"));
use std::collections::VecDeque;
fn main() {
    let mut random = 0xf04294ca17u64;
    let mut q = GcContentWindow::default();
    let mut rows = [GcContentQueued::default(); 32];
    let mut live = VecDeque::new();
    let mut roots = [false; 32];
    let initial = [GcContentQueued {
        tick: 0,
        id: 1,
        digest: 2,
        slot: 3,
        root: 4,
    }];
    assert_eq!(
        gc_content_latest(q, &rows, &initial, 1, 2, false)
            .unwrap()
            .kind,
        2
    );
    for (id, digest, duplicate) in [(0, 2, false), (1, 3, false), (1, 2, true)] {
        assert_eq!(
            gc_content_latest(q, &rows, &initial, id, digest, duplicate)
                .unwrap()
                .kind,
            0
        );
    }
    let seed = include_str!("vectors")
        .lines()
        .find(|line| line.starts_with("life "))
        .unwrap();
    let mut parts = seed
        .split_whitespace()
        .skip(2)
        .map(|s| s.parse::<u64>().unwrap());
    let id = parts.next().unwrap();
    let digest = parts.nth(1).unwrap();
    assert_eq!(
        gc_content_offer(&mut q, &mut rows, 5, id, digest, 7).unwrap(),
        0
    );
    assert_eq!(gc_content_take_due(&mut q, &rows, 4).unwrap().kind, 0);
    assert_eq!(
        gc_content_take_due(&mut q, &rows, 5).unwrap().digest,
        digest
    );
    assert_eq!(
        gc_content_latest(q, &rows, &[], id, digest, false)
            .unwrap()
            .kind,
        0
    );
    assert_eq!(
        gc_content_take_due(&mut q, &rows, u64::MAX).unwrap().kind,
        0
    );
    let mut count = 0;
    for step in 0..100_000 {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
        let id = (random >> 17) & 3;
        let digest = (random >> 24) & 7;
        let tick = if random & 32 == 0 {
            u64::MAX
        } else {
            (random >> 9) & 7
        };
        if random % 5 < 3 {
            let before = (q, rows);
            let root = gc_content_offer(&mut q, &mut rows, tick, id, digest, step).unwrap();
            if live.len() == rows.len() {
                assert_eq!(root, u32::MAX);
                assert_eq!((q, rows), before);
            } else {
                assert!(!std::mem::replace(&mut roots[root as usize], true));
                let at = live.partition_point(|r: &GcContentQueued| r.tick <= tick);
                live.insert(
                    at,
                    GcContentQueued {
                        tick,
                        id,
                        digest,
                        slot: step,
                        root,
                    },
                );
            }
        } else {
            let r = gc_content_take_due(&mut q, &rows, tick).unwrap();
            if live.front().is_some_and(|v| v.tick <= tick) {
                let v = live.pop_front().unwrap();
                assert_eq!(
                    (r.kind, r.slot, r.digest, r.root),
                    (1, v.slot, v.digest, v.root)
                );
                assert!(std::mem::take(&mut roots[r.root as usize]));
            } else {
                assert_eq!(r.kind, 0);
            }
        }
        let newest = live.iter().rev().find(|r| r.id == id && r.digest == digest);
        let r = gc_content_latest(q, &rows, &initial, id, digest, false).unwrap();
        if let Some(v) = newest {
            assert_eq!(
                (r.kind, r.slot, r.digest, r.root),
                (1, v.slot, v.digest, v.root)
            );
            assert_eq!(
                gc_content_latest(q, &rows, &initial, id, digest, true)
                    .unwrap()
                    .kind,
                0
            );
        } else if (id, digest) == (1, 2) {
            assert_eq!((r.kind, r.slot, r.digest, r.root), (2, 3, 2, 4));
        } else {
            assert_eq!(r.kind, 0);
        }
        assert!(
            live.iter()
                .eq(rows[q.first as usize..q.end as usize].iter()),
            "step {step}"
        );
        count += 1;
    }
    for (first, end) in [(1, 0), (0, 33)] {
        let mut bad = GcContentWindow { first, end };
        let before = (bad, rows);
        assert!(gc_content_offer(&mut bad, &mut rows, 0, 0, 0, 0).is_err());
        assert!(gc_content_take_due(&mut bad, &rows, 0).is_err());
        assert!(gc_content_latest(bad, &rows, &[], 0, 0, false).is_err());
        assert_eq!((bad, rows), before);
    }
    println!("{count}");
}

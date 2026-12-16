#![allow(dead_code, unused_imports)]
include!(concat!(env!("OUT_DIR"), "/original.rs"));
use std::panic::{catch_unwind, AssertUnwindSafe};
fn row(name: &str, v: Vec<u32>) {
    print!("{} {}", name, 4 * (v.len() + 1));
    for w in v {
        print!(" {}", w)
    }
    println!()
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    row("chains", chains::run());
    planned_draws();
    cuts();
    scope_users();
    for old in 0..4u32 {
        for new in 0..4u32 {
            let draw = |flags: u32| Draw {
                told_pose: flags & 1 != 0,
                count: (flags & 2 != 0).then_some(0),
            };
            let before = Row {
                record: draw(old),
                told_pose: old & 1 != 0,
            };
            let mut table = Seams {
                counted: vec![1, 7],
            };
            if old & 2 != 0 {
                table.counted.insert(1, 3)
            }
            let change = table.edit(3, draw(new), Some(&before));
            let mut v = vec![old, new, change as u32, table.counted.len() as u32];
            v.extend(table.counted);
            row("seams", v);
        }
    }
    for i in 0..64u32 {
        let payload = (i % 2 != 0).then_some(PayloadId {
            index: 0xabcdef00 + i,
            len: 1,
            generation: i,
            owner: 7,
            renderer: 55,
        });
        let rec = Record {
            pose: i * 0x1020304,
            payload,
            words: [i * 0x10234, !i],
            poses: None,
            sort: 0,
            clip: i + 1,
            count: Some(i),
        };
        let mut v = vec![
            rec.pose,
            i % 2,
            0xabcdef00 + i,
            rec.words[0],
            rec.words[1],
            rec.clip,
        ];
        for w in rec.encode().chunks_exact(4) {
            v.push(u32::from_le_bytes(w.try_into().unwrap()))
        }
        row("record", v)
    }
    for pairs in [
        vec![],
        vec![(0, 1)],
        vec![
            (7, 8),
            (3, 5),
            (1, 2),
            (3, 9),
            (10, u32::MAX),
            (12, 0),
            (4, 17),
        ],
    ] {
        let t = Counts::new(pairs.clone());
        let breaks: Vec<u32> = (0..pairs.len() as u32).map(|x| 2 * x).collect();
        for start in 0..16 {
            for end in [0, start, start + 1, 9, 16] {
                let mut v = vec![pairs.len() as u32, start, end];
                for &(i, n) in &pairs {
                    v.extend([i, n])
                }
                v.extend(match t.next(start, end) {
                    Some((i, n)) => [1, i, n],
                    None => [0, 0, 0],
                });
                row("counts", v);
            }
            for linear in [true, false] {
                let mut v = vec![breaks.len() as u32, start, linear as u32];
                v.extend(&breaks);
                let (found, n) = break_search(&breaks, start, linear);
                v.push((n * 2) as u32 + u32::from(found));
                row("breaks", v);
            }
        }
    }
    let mut seed = 72219_u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 23) as f32 / 4.
    };
    let mut rects = vec![
        [0., 0., 1., 1.],
        [3.5, 4.5, 0., 1.],
        [3.5, 4.5, 1., 0.],
        [-1., 2., 3., 4.],
        [0., 0., -1., 1.],
        [0., 0., 1., -1.],
        [f32::INFINITY, 0., 1., 1.],
        [0., f32::NAN, 1., 1.],
        [0., 0., f32::INFINITY, 1.],
        [0., 0., 1., f32::NAN],
        [2147483648., 0., 512., 4.],
        [3.0e9, 3.0e9, 1e10, 1e10],
        [1., 2., f32::MAX, f32::MAX],
    ];
    for _ in 0..80 {
        rects.push([next() - 32., next() - 32., next(), next()])
    }
    for r in rects {
        for (bounds, scale) in [
            ([0, 0, 32, 32], 0.5),
            ([3, 4, 129, 69], 1.5),
            ([0, 0, u32::MAX, u32::MAX], 1.),
        ] {
            let mut t = ClipTable::default();
            let mut v = r.map(f32::to_bits).to_vec();
            v.extend(bounds);
            v.push(f32::to_bits(scale));
            match catch_unwind(AssertUnwindSafe(|| t.alloc(r, "clips", 7, 4))) {
                Err(_) => v.push(0),
                Ok(id) => {
                    v.push(id.slot() as u32);
                    v.extend(
                        t.scissor(id.slot(), bounds, scale)
                            .map_or([0; 4], |r| [r.x, r.y, r.width, r.height]),
                    );
                }
            }
            row("scissor", v)
        }
    }
    let mut t = ClipTable::default();
    let r = [1., 2., 3., 4.];
    let mut ids = Vec::new();
    for _ in 0..64 {
        ids.push(t.alloc(r, "clips", 7, 4))
    }
    let over = catch_unwind(AssertUnwindSafe(|| t.alloc(r, "clips", 7, 4))).is_err();
    for i in [63usize, 1, 17] {
        t.free(ids[i], "clips", 7, 4)
    }
    let mut v = vec![over as u32];
    for _ in 0..3 {
        let id = t.alloc(r, "clips", 7, 4);
        v.extend([id.slot() as u32, id.generation]);
    }
    row("reuse", v);
}

fn cuts() {
    let mut seed = 771_211u32;
    for i in 0..52 {
        let mut order = vec![0, 1, 1, 64, 64, 0, 1, 1, 1, 0];
        if i == 1 {
            order.fill(0);
        } else if i > 2 {
            for slot in &mut order {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                *slot = seed >> 30;
            }
        }
        let spans = vec![(0, 0), (0, 4), (4, 6), (7, 10)];
        let mut v = order.clone();
        let mut clips = ClipTable::default();
        clips.active_refs = (i != 2) as u32;
        v.push(clips.active_refs);
        let store = Store {
            clips: Some(Box::new(clips)),
            order,
        };
        let (parts, ids) = split_spans(&store, spans);
        v.push(ids.len() as u32);
        for ((lo, hi), id) in parts.into_iter().zip(ids) {
            v.extend([lo, hi, id.into()]);
        }
        row("cuts", v)
    }
}

fn scope_users() {
    let mut table = ClipTable::default();
    table.alloc([1., 2., 3., 4.], "scoped", 7, 9);
    table.alloc([1., 2., 3., 4.], "scoped", 7, 9);
    let scopes = [
        None,
        Some(ViewId(0)),
        Some(ViewId(u32::MAX)),
        Some(ViewId(7)),
    ];
    let key = |s: Scope| s.map_or(0, |x| u64::from(x.0) + 1);
    let mut words = Vec::new();
    for (s, old, next) in [
        (3, 0, 1),
        (1, 0, 1),
        (0, 0, 1),
        (2, 0, 1),
        (1, 0, 1),
        (0, 1, 2),
        (2, 1, 1),
        (3, 1, 0),
        (1, 1, 2),
        (1, 1, 0),
        (2, 1, 0),
        (3, 0, 1),
        (3, 1, 0),
        (0, 2, 0),
        (1, 2, 0),
    ] {
        let scope = scopes[s];
        table.ref_change(scope, old, next);
        words.extend([
            key(scope) as u32,
            (key(scope) >> 32) as u32,
            old,
            next,
            table.active_refs,
        ]);
        for slot in &table.slots {
            words.push(slot.users.len() as u32);
            for (sk, n) in slot.users.iter() {
                let k = key(sk.0);
                words.extend([k as u32, (k >> 32) as u32, *n]);
            }
        }
    }
    row("uses", words);
}

fn planned_draws() {
    for pairs in [
        vec![],
        vec![(1, 64)],
        vec![(1, 16_384)],
        vec![(1, 0)],
        vec![(0, 2), (1, 3), (2, 4), (3, 9), (5, 0), (7, 3), (8, 5)],
        vec![(6, 12), (4, 3), (6, 5), (8, 4)],
        vec![(1, u32::MAX)],
        vec![(0, 1), (8, u32::MAX)],
    ] {
        for selected in [false, true] {
            for vertices in [1, 6] {
                let mut out = Vec::new();
                let err = catch_unwind(AssertUnwindSafe(|| {
                    planning::draw(pairs.clone(), selected, vertices, &mut out)
                }))
                .is_err();
                let mut v = vec![
                    pairs.len() as u32,
                    selected as u32,
                    vertices,
                    err as u32,
                    out.len() as u32,
                ];
                for &(i, n) in &pairs {
                    v.extend([i, n])
                }
                for b in out {
                    assert_eq!(b.spans.len(), 1);
                    assert!(b.clips.is_empty());
                    v.extend([
                        b.pipeline,
                        b.geometry,
                        b.range.0,
                        b.range.1,
                        b.range.2 as u32,
                        b.spans[0].0,
                        b.spans[0].1,
                        b.scope,
                        b.indexed as u32,
                        b.deferred as u32,
                    ]);
                }
                row("planned", v)
            }
        }
    }
}

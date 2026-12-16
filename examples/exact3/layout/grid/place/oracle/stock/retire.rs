#![allow(dead_code)]
extern crate alloc;
use exact_layout::*;
use std::collections::BTreeMap;

mod reference {
    include!(concat!(env!("GRID_REF"), "/src/placement.rs"));
}
mod adapter {
    include!("../adapter/placement.rs");
    include!("../adapter/occupancy.rs");
}

fn drain(arena: &FragmentArena) -> usize {
    let mut q = arena.release_queue();
    let mut steps = 0;
    while !q.is_empty() {
        assert_eq!(q.drain(1), 1);
        steps += 1;
        assert!(steps < 10000);
    }
    steps
}

// Cancel after every possible charged prefix. This includes heap entries
// before sort and distinct wide words, locked rows and both coverage maps.
fn schedule(dense: bool, column: bool, mask: u8, count: i32, refuse: bool) -> (u32, usize) {
    use GridLine::*;
    let mut tree = SimpleTree::default();
    let root = tree.insert(None, BoxStyle::default());
    for i in 0..count {
        let mut s = BoxStyle {
            order: if i % 3 == 0 { -1 } else { 1 },
            ..Default::default()
        };
        let x = if count > 64 || i < 12 { Line(65) } else { Auto };
        let y = if count > 64 || i < 24 {
            Line(1 + i)
        } else {
            Auto
        };
        s.grid_item.placement = [[x, Span(1 + (i % 13) as u32)], [y, Span(1)]];
        if column {
            s.grid_item.placement.swap(0, 1);
        }
        if refuse && i == count - 1 {
            s.grid_item.placement[1] = [Auto, Span(4097)];
        }
        tree.insert(Some(root), s);
    }
    let flow = GridAutoFlow {
        axis: if column {
            GridFlowAxis::Column
        } else {
            GridFlowAxis::Row
        },
        packing: if dense {
            GridPacking::Dense
        } else {
            GridPacking::Sparse
        },
    };
    let mut longest = 0;
    let mut mismatches = 0;
    let explicit = if column { [40, 150] } else { [150, 40] };
    for stop in 0..800 {
        let a = FragmentArena::default();
        let b = FragmentArena::default();
        let mut r =
            reference::Placement::new(explicit, flow, BoxChildren::new(root), count as usize, None)
                .unwrap();
        let mut k =
            adapter::Placement::new(explicit, flow, BoxChildren::new(root), count as usize, None)
                .unwrap();
        for axis in 0..2 {
            if mask & (1 << axis) != 0 {
                r.coverage[axis] = Some(BTreeMap::new());
                k.repeat_flags |= 4 << axis;
            }
        }
        let ctx = StepContext {
            prior: None,
            tree: &tree,
            arena: &a,
            node: root,
            key: None,
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        let mut outcome = Ok(false);
        for _ in 0..stop {
            outcome = r.step(&ctx);
            assert_eq!(k.step(&ctx), outcome);
            assert_eq!((r.first, r.end), (k.first, k.end));
        }
        if outcome == Ok(true) {
            for (x, y) in r.items.iter().zip(&k.items) {
                assert_eq!(x.node, y.node);
                for axis in 0..2 {
                    assert_eq!(x.range(axis, r.first[axis]), y.range(axis, k.first[axis]));
                }
            }
            for axis in 0..2 {
                let map = r.coverage[axis].as_ref();
                for line in r.first[axis] - 1..=r.end[axis] + 1 {
                    let expected = map.and_then(|m| m.get(&line)).copied();
                    assert_eq!(
                        k.covered_line(axis, line),
                        expected,
                        "coverage mismatch at {axis}/{line}"
                    );
                }
            }
            assert_eq!(r.items.len(), k.items.len());
        }
        r.retire(&a);
        k.retire(&b);
        drop(r);
        drop(k);
        let expected = drain(&a);
        let actual = drain(&b);
        if expected != actual {
            if mismatches == 0 {
                eprintln!("dense={dense}, after {stop} steps, Rust={expected}, K={actual}");
            }
            mismatches += 1;
        }
        longest = longest.max(expected);
        if outcome != Ok(false) {
            assert_eq!(outcome.is_err(), refuse);
            let prefixes = stop + 1;
            if !column && mask == 3 && count == 36 && !refuse {
                // Preserve the two original rows consumed by the grid audit.
                println!(
                    "dense={dense}, prefixes={prefixes}, mismatches={mismatches}, max={longest}"
                );
            } else {
                println!("dense={dense}, column={column}, mask={mask}, children={count}, refused={refuse}, prefixes={prefixes}, mismatches={mismatches}, max={longest}");
            }
            return (stop + 1, mismatches);
        }
    }
    panic!("placement never completed")
}

// Refuse reentry, early cleanup, malformed loans and double retirement.
fn guards() {
    let mut s = gd_place::cells::host::Session::new(1).unwrap();
    s.create(0).unwrap();
    let mut sizes = [u32::MAX; 5];
    assert!(!s.retire(0, &mut sizes).unwrap());
    assert_eq!(s.init(0, 3, 4, 4096, false, false).unwrap(), 0);
    assert!(!s.release(0, 0).unwrap());
    assert!(!s.retire(0, &mut sizes[..4]).unwrap());
    assert_eq!(sizes, [u32::MAX; 5]);
    assert!(s.retire(0, &mut sizes).unwrap());
    assert_eq!(sizes, [0; 5]);
    assert!(!s.retire(0, &mut sizes).unwrap());
    assert_eq!(s.advance(0, &[1], 0, &mut [0; 8]).unwrap(), 3);
    assert!(!s.set(0, 1, 0).unwrap());
    assert!(!s.clear_step(0).unwrap());
    assert_eq!(s.scan(0, false, &[0; 14], &mut [0; 4]).unwrap(), 3);
    for which in 0..=5 {
        assert!(!s.release(0, which).unwrap());
    }
    s.destroy(0).unwrap();

    // A successful binding that silently skips release would still let
    // the frame drain its iterator. Verify exhaustion in the owner too.
    s.create(0).unwrap();
    assert_eq!(s.init(0, 100, 20, 4096, false, false).unwrap(), 0);
    for row in 0..9 {
        let mut data = [0; 13];
        data[0] = 2;
        data[1] = row.into();
        data[3] = 1;
        assert_eq!(s.advance(0, &data, 0, &mut [0; 8]).unwrap(), 0);
        assert!(s.set(0, 64, row).unwrap());
    }
    assert!(s.retire(0, &mut sizes).unwrap());
    assert_eq!(sizes, [9, 9, 0, 0, 0]);
    for _ in 0..9 {
        assert!(s.release(0, 0).unwrap());
        assert!(s.release(0, 1).unwrap());
    }
    assert!(!s.release(0, 0).unwrap());
    assert!(!s.release(0, 1).unwrap());
    s.destroy(0).unwrap();

    // Two adjacent unit items retain the zero delta at their common edge.
    s.create(0).unwrap();
    assert_eq!(s.init(0, 2, 1, 4096, false, false).unwrap(), 0);
    for node in 0..2 {
        let mut data = [0; 13];
        data[0] = 2;
        data[1] = node;
        assert_eq!(s.advance(0, &data, 15, &mut [0; 8]).unwrap(), 0);
    }
    let mut dst = [0; 8];
    let mut code = s.advance(0, &[1], 15, &mut dst).unwrap();
    for _ in 0..64 {
        if code != 0 {
            break;
        }
        code = s.advance(0, &[], 15, &mut dst).unwrap();
    }
    assert_eq!(code, 1);
    let mut delta = [42];
    for (axis, line, status, value) in [
        (0, 0, 2, 1),
        (0, 1, 2, 0),
        (0, 2, 2, -1),
        (1, 1, 2, -2),
        (1, 2, 1, 0),
    ] {
        assert_eq!(s.coverage(0, axis, line, &mut delta).unwrap(), status);
        assert_eq!(delta, [value]);
    }
    assert!(s.retire(0, &mut sizes).unwrap());
    assert_eq!(sizes[3..], [3, 2], "unequal release queue lengths");
    // An invalid group must leave the live block keys untouched.
    assert!(!s.release(0, 5).unwrap());
    for which in [4, 3, 3, 4, 3] {
        assert!(s.release(0, which).unwrap());
    }
    for which in [3, 4] {
        assert!(!s.release(0, which).unwrap());
    }
    s.destroy(0).unwrap();
}

fn main() {
    let mut total = 0;
    let mut mismatches = 0;
    // Keep the original two 36-child cases first. Also cancel with
    // 7, 8 and 9 order keys remaining at a refusal, transpose the axes,
    // disable each coverage map, and cross a 64-entry clear batch.
    for (column, mask, count, refuse) in [
        (false, 3, 36, false),
        (true, 3, 36, false),
        (false, 1, 36, false),
        (false, 2, 36, false),
        (false, 0, 36, false),
        (false, 0, 8, true),
        (false, 0, 9, true),
        (false, 0, 10, true),
        (false, 3, 80, false),
    ] {
        for dense in [false, true] {
            let (tested, failed) = schedule(dense, column, mask, count, refuse);
            total += tested;
            mismatches += failed;
        }
    }
    println!("total={total}, mismatches={mismatches}");
    assert_eq!(mismatches, 0, "unequal release queue lengths");
    guards();
}

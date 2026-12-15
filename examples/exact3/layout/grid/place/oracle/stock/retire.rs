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
fn schedule(dense: bool) -> (u32, usize) {
    use GridLine::*;
    let mut tree = SimpleTree::default();
    let root = tree.insert(None, BoxStyle::default());
    for i in 0..36 {
        let mut s = BoxStyle {
            order: if i % 3 == 0 { -1 } else { 1 },
            ..Default::default()
        };
        let x = if i < 12 { Line(65) } else { Auto };
        let y = if i < 24 { Line(1 + i) } else { Auto };
        s.grid_item.placement = [[x, Span(1 + (i % 13) as u32)], [y, Span(1)]];
        tree.insert(Some(root), s);
    }
    let flow = GridAutoFlow {
        axis: GridFlowAxis::Row,
        packing: if dense {
            GridPacking::Dense
        } else {
            GridPacking::Sparse
        },
    };
    let mut longest = 0;
    let mut mismatches = 0;
    for stop in 0..500 {
        let a = FragmentArena::default();
        let b = FragmentArena::default();
        let mut r =
            reference::Placement::new([150, 40], flow, BoxChildren::new(root), 36, None).unwrap();
        let mut k =
            adapter::Placement::new([150, 40], flow, BoxChildren::new(root), 36, None).unwrap();
        r.coverage = [Some(BTreeMap::new()), Some(BTreeMap::new())];
        k.coverage = [Some(BTreeMap::new()), Some(BTreeMap::new())];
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
        let mut done = false;
        for _ in 0..stop {
            done = r.step(&ctx).unwrap();
            assert_eq!(k.step(&ctx).unwrap(), done);
            assert_eq!((r.first, r.end), (k.first, k.end));
        }
        if done {
            for (x, y) in r.items.iter().zip(&k.items) {
                assert_eq!(x.node, y.node);
                for axis in 0..2 {
                    assert_eq!(x.range(axis, r.first[axis]), y.range(axis, k.first[axis]));
                }
            }
            assert_eq!(r.coverage, k.coverage);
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
        if done {
            println!(
                "dense={dense}, prefixes={}, mismatches={mismatches}, max={longest}",
                stop + 1
            );
            return (stop + 1, mismatches);
        }
    }
    panic!("placement never completed")
}

// Refuse reentry, early cleanup, malformed loans and double retirement.
#[cfg(proposal)]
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
}

fn main() {
    #[cfg(proposal)]
    guards();
    let (_, x) = schedule(false);
    let (_, y) = schedule(true);
    assert_eq!(x + y, 0, "unequal release queue lengths");
}

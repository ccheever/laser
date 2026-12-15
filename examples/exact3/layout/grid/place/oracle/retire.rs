#![allow(dead_code)]
extern crate alloc;
use exact_layout::*;
use std::collections::BTreeMap;

mod reference {
    include!(concat!(env!("GRID_REF"), "/src/placement.rs"));
}
#[path = "adapter/placement.rs"]
mod adapter;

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
    for stop in 0..500 {
        let a = FragmentArena::default();
        let b = FragmentArena::default();
        let mut r =
            reference::Placement::new([150, 40], flow, BoxChildren::new(root), 36, None).unwrap();
        let mut k =
            adapter::Placement::new([150, 40], flow, BoxChildren::new(root), 36, None).unwrap();
        r.coverage = [Some(BTreeMap::new()), Some(BTreeMap::new())];
        k.coverage = [Some(k.coverage_view(0)), Some(k.coverage_view(1))];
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
            assert_eq!(r.items.len(), k.items.len());
        }
        if done {
            for (x, y) in r.items.iter().zip(&k.items) {
                assert_eq!(x.node, y.node);
                for axis in 0..2 {
                    assert_eq!(x.range(axis, r.first[axis]), y.range(axis, k.first[axis]));
                }
            }
            for axis in 0..2 {
                for (line, value) in r.coverage[axis].as_ref().unwrap() {
                    assert_eq!(*value, k.coverage[axis].as_ref().unwrap().read(*line));
                }
            }
        }
        r.retire(&a);
        k.retire(&b);
        drop(r);
        drop(k);
        let expected = drain(&a);
        assert_eq!(drain(&b), expected, "after {stop} transitions");
        longest = longest.max(expected);
        if done {
            return (stop + 1, longest);
        }
    }
    panic!("placement never completed")
}

fn main() {
    assert_eq!(
        adapter::MAX_GRID_TRACKS,
        gd_place::gd_place_maximum().unwrap() as usize
    );
    let (a, x) = schedule(false);
    let (b, y) = schedule(true);
    assert!(x > 8 && y > 8);
    println!("{} {} {} {}", a, x, b, y);
}

// The same caller is built with the stock crate and with the graph overlay.
// Keep each panic message on one line, including both keys on a mismatch.
use exact_layout::*;
use std::panic::{AssertUnwindSafe, catch_unwind};

fn outcome<T: std::fmt::Debug>(name: &str, action: impl FnOnce() -> T) {
    match catch_unwind(AssertUnwindSafe(action)) {
        Ok(v) => println!("{name} ok {v:?}"),
        Err(p) => {
            let msg = p
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| p.downcast_ref::<&str>().copied())
                .expect("panic text");
            println!("{name} panic {}", msg.escape_debug());
        }
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let node = NodeKey::default();
    let a = FragmentArena::default();
    let absent = FragmentId(7);
    outcome("get", || a.get(absent).index);
    outcome("with", || a.with(absent, |f| f.index));
    outcome("retain", || a.retain(absent));
    outcome("release", || a.release(absent));
    outcome("space", || {
        a.space(SpaceId(7));
    });
    outcome("lines", || a.lines(LinesId(7)).len());
    outcome("exclude", || {
        a.exclusions(ExclusionSpaceId(7));
    });
    outcome("empty-slot", || a.natural_flag(node, 0, 128));
    for slot in [3, 4, 127, 128, 255] {
        outcome("set", || a.set_natural_flag(node, 9, slot, true));
        outcome("same", || a.natural_flag(node, 9, slot));
        outcome("stale", || a.natural_flag(node, 8, slot));
    }
    let mut cache = NodeCache::new(&a, node);
    outcome("cache-absent", || {
        cache.store(Solver::Block, CacheKind::Layout, absent)
    });
    let other = a.insert(Fragment {
        node: NodeKey {
            index: 1,
            generation: 1,
        },
        ..Default::default()
    });
    outcome("cache-foreign", || {
        cache.store(Solver::Block, CacheKind::Layout, other)
    });
    let parent = a.insert(Fragment {
        children: vec![PlacedChild {
            fragment: other,
            offset: LayoutPoint::default(),
        }]
        .into(),
        ..Default::default()
    });
    for index in [0, 1, u32::MAX as usize, 1usize << 32, usize::MAX] {
        outcome("previous", || {
            a.prev_child_at(
                parent,
                index,
                NodeKey {
                    index: 1,
                    generation: 1,
                },
            )
        });
    }
    for (height, baseline, space) in [
        (-1, true, 7),
        (-1, true, 0),
        (-1, false, 0),
        (0, true, 0),
        (1, true, 0),
    ] {
        let arena = FragmentArena::default();
        outcome("scroll", || {
            let id = arena.insert(Fragment {
                key: (SpaceId(space), Epoch(0)),
                scroll: Some(Box::new(ScrollGeometry {
                    port: LayoutRect::default(),
                    overflow: LayoutRect::default(),
                })),
                size: LayoutSize {
                    width: LayoutUnit::ZERO,
                    height: LayoutUnit::from_raw(height),
                },
                baselines: Baselines {
                    first: baseline.then_some(LayoutUnit::from_raw(1)),
                    last: None,
                },
                ..Default::default()
            });
            arena.get(id).baselines.first.map(|v| v.raw())
        });
        outcome("live", || arena.fragment_count());
    }
    outcome("space-normalize", || {
        let arena = FragmentArena::default();
        let id = arena.intern_space(&ConstraintSpace::default(), &SubtreeDeps::default());
        let present = arena.space(id) == ConstraintSpace::default();
        arena.release_space(id);
        present
    });
}

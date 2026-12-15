// Supplemental measurement in a private copy of the original test binary.
use super::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counted;
thread_local! {
    static STATS: Cell<(u64, i64)> = const { Cell::new((0, 0)) };
}
#[global_allocator]
static ALLOCATOR: Counted = Counted;

unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            STATS.with(|s| {
                let (calls, live) = s.get();
                s.set((calls + 1, live + layout.size() as i64));
            });
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        STATS.with(|s| {
            let (calls, live) = s.get();
            s.set((calls, live - layout.size() as i64));
        });
        unsafe { System.dealloc(p, layout) };
    }
}

#[test]
fn retained_storage() {
    let mut sim = Sim::new::<Scattered>(
        Scatter {
            seed: 31,
            entities: 40,
            flat: false,
        },
        5,
        Identity::default(),
    )
    .unwrap();
    sim.edit(|w| {
        let live = boxes(w);
        let (a, b) = (live[0].0, live[1].0);
        let z = Vec3::ZERO;
        let close = Aabb {
            min: z,
            max: Vec3::splat(0.5),
        };
        let far = Aabb {
            min: Vec3::splat(8.),
            max: Vec3::splat(8.5),
        };
        let cycle = |g: &mut spatial::OverlapGrid<Two>| {
            g.update(w, b, close, z);
            assert_eq!(g.neighbors(a.index), &[b.index]);
            assert_eq!(g.neighbors(b.index), &[a.index]);
            g.update(w, b, far, z);
            assert!(g.neighbors(a.index).is_empty() && g.neighbors(b.index).is_empty());
            g.remove(b.index);
        };
        let base = STATS.with(Cell::get);
        let mut graph = spatial::OverlapGrid::<Two>::default();
        graph.update(w, a, close, z);
        for _ in 0..16 {
            cycle(&mut graph);
        }
        let warm = STATS.with(Cell::get);
        for _ in 0..10000 {
            cycle(&mut graph);
        }
        let end = STATS.with(Cell::get);
        drop(graph);
        let after = STATS.with(Cell::get);
        assert_eq!(end.1, warm.1, "live graph storage grew");
        assert_eq!(after.1, base.1, "graph storage retained after drop");
        if option_env!("MEASURE_K_GRAPH").is_some() {
            assert_eq!(end.0, warm.0, "adapter allocated after warm-up");
        }
        eprintln!(
            "10000 graph cycles, {} warm allocations, {} bytes held, {} bytes after drop",
            end.0 - warm.0,
            warm.1 - base.1,
            after.1 - base.1
        );
    });
}

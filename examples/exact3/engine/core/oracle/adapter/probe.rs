extern crate alloc;
use exact_core::CoreFault;
#[path = "window_probe.rs"]
mod view;

fn main() {
    // ID exhaustion can leave sparse coordinates including key zero.
    let mut broken = view::Window2D::new(4, 4, 0, 0).unwrap();
    broken.seed_counters(u64::MAX - 2, 1);
    assert_eq!(
        broken.scroll_step(0..3, 0..3).unwrap_err(),
        CoreFault::ResourceExhausted
    );
    let mut sparse = broken.clone();
    assert_eq!(sparse.version(), 1);
    assert_eq!(sparse.realized_count(), 2);
    assert_eq!(sparse.visible_cols(), 0..0);
    for col in 0..3 {
        let got = sparse
            .cell_id(view::CellCoord { row: 0, col })
            .map(|id| id.0);
        assert_eq!(
            got,
            [Some(u64::MAX - 2), Some(u64::MAX - 1), None][col as usize]
        );
    }
    let shrink = sparse.scroll_step(0..1, 0..1).unwrap();
    assert_eq!(shrink.left.len(), 1);
    assert_eq!(shrink.left[0].1 .0, u64::MAX - 1);
    assert_eq!(broken.realized_count(), 2);
    sparse.seed_counters(u64::MAX, u64::MAX);
    assert_eq!(
        sparse.scroll_step(0..0, 0..0).unwrap_err(),
        CoreFault::ResourceExhausted
    );
    assert_eq!(sparse.visible_rows(), 0..0);
    assert_eq!(sparse.realized_count(), 0);
    assert_eq!(sparse.clone().version(), u64::MAX);

    let mut native = exact_core::window2d::Window2D::new(4, 4, 1, 1).unwrap();
    let mut bridge = view::Window2D::new(4, 4, 1, 1).unwrap();
    for end in [0, 2, 0, 3] {
        native.scroll_step(0..end, 0..end).unwrap();
        bridge.scroll_step(0..end, 0..end).unwrap();
        let mut a = native.clone();
        let mut b = bridge.clone();
        for n in [end, 1, 4, 0] {
            let da = a.scroll_step(0..n, 0..n).unwrap();
            let db = b.scroll_step(0..n, 0..n).unwrap();
            assert_eq!(a.version(), b.version());
            assert_eq!(a.realized_count(), b.realized_count());
            assert_eq!(format!("{da:?}"), format!("{db:?}"));
            for r in 0..4 {
                for c in 0..4 {
                    let x = exact_core::window2d::CellCoord { row: r, col: c };
                    let y = view::CellCoord { row: r, col: c };
                    assert_eq!(a.cell_id(x).map(|id| id.0), b.cell_id(y).map(|id| id.0));
                }
            }
        }
        assert_eq!(native.version(), bridge.version());
    }
}

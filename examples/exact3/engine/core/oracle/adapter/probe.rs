extern crate alloc;
use exact_core::CoreFault;
#[path = "workspace/engine/core/src/window2d.rs"]
mod view;

fn main() {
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

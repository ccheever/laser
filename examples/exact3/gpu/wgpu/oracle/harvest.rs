// Included as a test module in a scratch copy for access to private decisions.
use super::*;
use std::cell::Cell;

#[test]
fn vectors() {
    use surfaces::{CanvasGot, CanvasStep, canvas_step};
    use wgpu::CurrentSurfaceTexture as Got;
    let configured = Cell::new(false);
    for (tag, answer) in [
        (0, CanvasGot::Success(7)), (1, CanvasGot::Suboptimal(7)),
        (2, CanvasGot::Outdated), (3, CanvasGot::Other("Timeout".to_string())),
        (4, CanvasGot::Other("Occluded".to_string())), (5, CanvasGot::Other("Lost".to_string())),
        (6, CanvasGot::Other("Validation".to_string())), (7, CanvasGot::Other("Outdated".to_string())),
    ] {
        configured.set(false);
        let action = match (canvas_step(answer, || configured.set(true)), configured.get()) {
            (CanvasStep::Draw(7), false) => 0,
            (CanvasStep::Skip(Presentation::PresentSkipped, None), true) => 1,
            (CanvasStep::Skip(Presentation::PresentSkipped, Some(_)), false) => 2,
            _ => unreachable!(),
        };
        println!("VECTOR wg_canvas(got: {tag})=={action}");
    }
    for got in [Got::Timeout, Got::Occluded, Got::Lost, Got::Validation] {
        assert!(matches!(CanvasGot::of(got), CanvasGot::Other(_)));
    }
}

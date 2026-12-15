use exact_motion::gesture::{GestureProgramEvent as E, PointerPhase::*, PointerSample};
use gestures::*;

fn pointer(
    node: u64,
    start: f64,
    s: &mut AppleGestureSession,
    events: &[(u32, exact_motion::gesture::PointerPhase, f64, f64, f64)],
) {
    for &(id, phase, x, y, dt) in events {
        let hit: &[u64] = if node == 10 && phase != Down {
            &[]
        } else {
            &[node]
        };
        let state = s
            .step_pointer(PointerSample::new(id, phase, x, y, start + dt), hit)
            .unwrap();
        print!("state {state}");
        for e in s.last_events() {
            let code = match e {
                E::Lifecycle { kind, .. } => *kind as u32,
                E::Present { .. } => 4,
                E::Haptic(_) => 5,
                E::Commit(_) => 6,
            };
            print!(" {code}");
        }
        println!();
    }
}

fn main() {
    let mut s = AppleGestureSession::new();
    for (node, t) in [(41, 0.), (42, 1.)] {
        s.register_dsl(node, "photo-transform(min-scale=0.6, max-scale=3.0)")
            .unwrap();
        pointer(
            node,
            t,
            &mut s,
            &[
                (1, Down, -40., 0., 0.),
                (2, Down, 40., 0., 0.005),
                (1, Move, -70., 0., 0.03),
                (2, Move, 90., 0., 0.035),
                (1, Up, -70., 0., 0.05),
                (2, Up, 90., 0., 0.055),
            ],
        );
    }
    for phase in [Up, Cancel, LostCapture] {
        let mut s = AppleGestureSession::new();
        s.observe(
            10,
            exact_motion::Property::Translate,
            exact_motion::Value::new(0., 0.),
            0.,
        );
        s.register_dsl(
            10,
            "detents(translate, 0, 300, 600, resistance=0.2, scroll=yield)",
        )
        .unwrap();
        pointer(
            10,
            0.,
            &mut s,
            &[
                (1, Down, 50., 0., 0.),
                (1, Move, 50., 10., 0.01),
                (1, Move, 50., 320., 0.05),
                (1, phase, 50., 320., 0.08),
            ],
        );
    }
}

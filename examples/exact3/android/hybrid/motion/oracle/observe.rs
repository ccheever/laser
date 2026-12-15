#[test]
fn ah_curves() {
    use exact_motion::Easing;
    for curve in (-3..9).chain([i32::MIN, i32::MAX]) {
        let mut code = 0u32;
        if let Some(t) =
            android_transition(TransitionProperty::All, curve, 2., 3., [1., 2., 3., 4.])
        {
            code = match t.timing {
                TimingFunction::Easing(e) => match e {
                    Easing::Linear => 1,
                    Easing::Ease => 2,
                    Easing::EaseIn => 3,
                    Easing::EaseOut => 4,
                    Easing::EaseInOut => 5,
                    Easing::CubicBezier { .. } => 7,
                    _ => unreachable!(),
                },
                TimingFunction::Spring(_) => 6,
            };
            if t.duration == 2. {
                code |= 256
            } else {
                assert_eq!(t.duration, 0.)
            }
            if t.delay == 3. {
                code |= 512
            } else {
                assert_eq!(t.delay, 0.)
            }
        }
        crate::ah_trace::emit(2, &curve.to_le_bytes(), &code.to_le_bytes());
    }
    for phase in [3, 4, 5, u32::MAX] {
        HybridGestureSession::new(0.).step_pointer(1, phase, 0., 0., 0., 0., 0., &[]);
    }
}

macro_rules! slop_trace {
    ($slop:expr, $default:expr, $got:expr) => {
        crate::ah_trace::emit(
            6,
            &crate::ah_trace::words(&[$slop.to_bits(), $default.to_bits()]),
            &$got.to_le_bytes(),
        );
    };
}

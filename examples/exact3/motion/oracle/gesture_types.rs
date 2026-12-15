#[cfg(test)]
mod types_probe {
    use super::*;
    use crate::gesture::{swipe_displacement, CONSTANTS};
    // ROWS
    fn emit(id: u8, body: &[u8]) {
        let mut bytes = vec![id, u8::try_from(body.len()).unwrap()];
        bytes.extend(body);
        println!(
            "SPEC {}",
            bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
        );
    }
    fn numbers(values: &[f64]) -> Vec<u8> {
        values
            .iter()
            .flat_map(|x| x.to_bits().to_le_bytes())
            .collect()
    }
    fn swipe(base: f64, delta: f64) -> f64 {
        let answer = swipe_displacement(base, delta);
        emit(0, &numbers(&[base, delta, answer]));
        answer
    }
    impl GestureSpec {
        /// Record the original validation result.
        pub fn validate(&self) -> Result<(), GestureError> {
            let result = self.original_validate();
            let mut body = numbers(&spec_row(self));
            if let Err(GestureError::InvalidSpec(reason)) = &result {
                body.extend(reason.as_bytes());
            }
            emit(1, &body);
            result
        }
    }
    #[test]
    fn combinations() {
        emit(2, &numbers(&CONSTANTS));
        for a in 0..=255 {
            let action = TouchAction::from_bits(a);
            let mut row = vec![a, action.bits()];
            row.extend(action.as_css().bytes());
            emit(3, &row);
            if a < 64 {
                for b in 0..64 {
                    emit(
                        4,
                        &[a, b, action.intersect(TouchAction::from_bits(b)).bits()],
                    );
                }
            }
        }
        for (i, f) in [
            PlatformFeel::ios(),
            PlatformFeel::android(),
            PlatformFeel::web(),
        ]
        .into_iter()
        .enumerate()
        {
            emit(
                5,
                &numbers(&[
                    i as f64,
                    f.slop,
                    f.deceleration_tau_s,
                    f.spring.stiffness,
                    f.spring.damping,
                    f.spring.mass,
                ]),
            );
        }
        for phase in [
            PointerPhase::Down,
            PointerPhase::Move,
            PointerPhase::Up,
            PointerPhase::Cancel,
            PointerPhase::LostCapture,
        ] {
            let p = PointerSample::new(u32::MAX, phase, -0., 2., 0.25);
            emit(
                6,
                &numbers(&[
                    p.pointer_id as f64,
                    p.phase as u8 as f64,
                    p.x,
                    p.y,
                    p.time_s,
                    p.edge.leading,
                    p.edge.trailing,
                ]),
            );
        }
        for (op, item) in [
            GestureSpec::tap(),
            GestureSpec::multi_tap(7),
            GestureSpec::long_press(0.3),
            GestureSpec::pan(PanAxes::Horizontal),
            GestureSpec::pan(PanAxes::Vertical),
            GestureSpec::pan(PanAxes::Any),
            GestureSpec::pinch(),
            GestureSpec::rotate(),
        ]
        .into_iter()
        .enumerate()
        {
            let mut row = vec![op as u8];
            row.extend(numbers(&spec_row(&item)));
            emit(7, &row);
            for j in 1..9 {
                for v in [
                    -1.,
                    0.,
                    1.,
                    16.,
                    17.,
                    std::f64::consts::FRAC_PI_2,
                    f64::NAN,
                    f64::INFINITY,
                ] {
                    let mut r = spec_row(&item);
                    r[j] = v;
                    if r[0] == 2. {
                        r[1] = r[1].clamp(0., 2.);
                        r[6] = r[6].clamp(0., 2.);
                        if j == 8 {
                            r[6] = 2.;
                        }
                    }
                    let _ = unpack_spec(&r).validate();
                }
            }
        }
        let mut seed = 629799u64;
        let mut random = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed % 100000) as f64 / 99. - 500.
        };
        for _ in 0..240 {
            swipe(random(), random());
            let _ = GestureSpec::Tap {
                max_slop: random(),
                max_duration_s: random(),
                required_taps: random() as u8,
                max_tap_gap_s: random(),
                max_tap_distance: random(),
            }
            .validate();
        }
        for (i, e) in [
            GestureError::InvalidSample("∆"),
            GestureError::InvalidSpec("bad"),
            GestureError::ContactLimitExceeded,
            GestureError::RecognizerLimitExceeded,
            GestureError::UnknownGesture,
            GestureError::ConflictingRelation("same"),
            GestureError::CyclicRelation,
            GestureError::DepthExceeded,
            GestureError::UnobservedSlot {
                node: u64::MAX,
                property: Property::Opacity,
            },
            GestureError::from(crate::EngineError::NonFinite),
        ]
        .into_iter()
        .enumerate()
        {
            let detail = match &e {
                GestureError::InvalidSample(s)
                | GestureError::InvalidSpec(s)
                | GestureError::ConflictingRelation(s) => s.to_string(),
                GestureError::UnobservedSlot { property, .. } => property.name().to_string(),
                GestureError::EngineRefused(e) => format!("{e:?}"),
                _ => String::new(),
            };
            let mut row = vec![i as u8, detail.len() as u8];
            row.extend(detail.bytes());
            row.extend(e.to_string().bytes());
            emit(8, &row);
        }
    }
    // CASES
}

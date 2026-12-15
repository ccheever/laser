extern crate stock as exact_motion;
include!("cases.rs");

trait Capture {
    fn capture_progress(&self, input: f64) -> f64;
    fn capture_validate(&self) -> Result<(), EasingError>;
}

impl Capture for Easing {
    fn capture_progress(&self, x: f64) -> f64 {
        emit(self, x);
        self.progress(x)
    }
    fn capture_validate(&self) -> Result<(), EasingError> {
        emit(self, 0.5);
        self.validate()
    }
}

fn number(data: &mut Vec<u8>, x: f64) {
    let bits = if x.is_nan() {
        f64::NAN.to_bits()
    } else {
        x.to_bits()
    };
    data.extend(bits.to_le_bytes());
}

fn emit(curve: &Easing, input: f64) {
    let mut args = [0.0; 4];
    let mut stops = &[][..];
    let (tag, count, position): (u8, u16, u8) = match curve {
        Easing::Linear => (0, 0, 0),
        Easing::Ease => (1, 0, 0),
        Easing::EaseIn => (2, 0, 0),
        Easing::EaseOut => (3, 0, 0),
        Easing::EaseInOut => (4, 0, 0),
        Easing::CubicBezier { x1, y1, x2, y2 } => {
            args = [*x1, *y1, *x2, *y2];
            (5, 0, 0)
        }
        Easing::Steps { count, position } => (6, *count, *position as u8),
        Easing::PiecewiseLinear(s) => {
            stops = s;
            (7, 0, 0)
        }
    };
    let err = curve.validate().err();
    let mut data = vec![
        tag,
        position,
        err.map_or(0, |e| 1 + e as u8),
        curve.is_finite() as u8,
    ];
    data.extend(u32::from(count).to_le_bytes());
    for v in args {
        number(&mut data, v);
    }
    number(&mut data, input);
    number(&mut data, curve.progress(input));
    number(&mut data, curve.progress_from(input, true));
    data.extend((stops.len() as u32).to_le_bytes());
    for stop in stops {
        number(&mut data, stop.input);
        number(&mut data, stop.output);
    }
    for s in [curve.css(), err.map_or(String::new(), |e| e.to_string())] {
        data.extend((s.len() as u32).to_le_bytes());
        data.extend(s.as_bytes());
    }
    for byte in data {
        print!("{byte:02x}");
    }
    println!();
}

fn main() {
    run_cases();
    let mut seed = 0x78d33114u32;
    let mut uniform = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        f64::from(seed) / f64::from(u32::MAX)
    };
    for _ in 0..32 {
        let c = Easing::CubicBezier {
            x1: uniform(),
            y1: uniform() - 0.5,
            x2: uniform(),
            y2: uniform() + 0.5,
        };
        emit(&c, uniform());
    }
    for i in StepPosition::ALL {
        emit(
            &Easing::Steps {
                count: 65535,
                position: i,
            },
            1.,
        );
        emit(
            &Easing::Steps {
                count: 5,
                position: i,
            },
            -0.,
        );
    }
    for len in [0, 1, 2, 64, 65] {
        let v = (0..len)
            .map(|i| LinearStop {
                input: i as f64 / 64.,
                output: -(i as f64),
            })
            .collect();
        emit(&Easing::PiecewiseLinear(v), 0.5);
    }
    for x in [
        f64::NAN,
        f64::INFINITY,
        f64::MAX,
        f64::MIN_POSITIVE,
        16777218.,
        100000008.,
    ] {
        emit(
            &Easing::CubicBezier {
                x1: 0.,
                y1: x,
                x2: 1.,
                y2: -0.,
            },
            0.5,
        );
    }
    emit(
        &Easing::PiecewiseLinear(vec![
            LinearStop {
                input: 0.,
                output: 1.,
            },
            LinearStop {
                input: 1.,
                output: f64::NAN,
            },
        ]),
        0.5,
    );
}

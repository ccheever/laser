// The public oracle links the stock crate. For private Running only,
// compile its unchanged source in this observer with the same imports.
use stock::{easing, property, spring};
use stock::{
    Easing as E, Property as P, SpringConfig as S, StepPosition, TimingFunction as T,
    Transition as D, TransitionError as Error, TransitionProperty as Selector, Transitions, Value,
};
#[allow(dead_code)]
#[path = "stock/motion/src/transition.rs"]
mod private;
use private::{Curve, Running};

fn byte(x: u8) {
    print!("{x:02x}");
}
fn word(x: u32) {
    print!("{:08x}", x.swap_bytes());
}
fn number(x: f64) {
    print!(
        "{:016x}",
        (if x.is_nan() { f64::NAN } else { x })
            .to_bits()
            .swap_bytes()
    );
}
fn value(v: Value) {
    for x in v.components() {
        number(x)
    }
    number(v.oklab as u8 as f64);
}
fn text(s: &str) {
    word(s.len() as u32);
    for b in s.bytes() {
        byte(b);
    }
}
fn selector(s: Selector) -> u8 {
    match s {
        Selector::All => 29,
        Selector::BorderColor => 30,
        Selector::Property(p) => p as u8,
    }
}
fn selectors(props: &[P]) {
    for s in props
        .iter()
        .map(|p| p.name())
        .chain([
            "all",
            "border-color",
            "--exact-tint",
            "bogus",
            "Opacity",
            "",
            "çolor",
        ])
        .chain(include!("bounded_inputs.rs"))
    {
        byte(0);
        text(s);
        let x = Selector::from_name(s);
        byte(x.map_or(255, selector));
        text(x.map_or("", Selector::css_name));
        for &p in props {
            byte(x.is_some_and(|v| v.covers(p)) as u8);
        }
        println!();
    }
}
fn code(e: Option<Error>) -> u8 {
    use spring::SpringError::*;
    match e {
        None => 0,
        Some(Error::TooMany) => 1,
        Some(Error::NonFinite("duration")) => 2,
        Some(Error::NonFinite(_)) => 3,
        Some(Error::NegativeDuration) => 4,
        Some(Error::SpringDeclaresDuration) => 5,
        Some(Error::SpringNegativeDelay) => 6,
        Some(Error::Easing(e)) => 11 + e as u8,
        Some(Error::Spring(e)) => {
            20 + match e {
                NonFinite("stiffness") => 1,
                NonFinite("damping") => 2,
                NonFinite(_) => 3,
                NonPositiveStiffness => 4,
                NegativeDamping => 5,
                NonPositiveMass => 6,
                OutOfRange => 7,
            }
        }
    }
}
fn declaration(d: &D, p: P) {
    byte(1);
    byte(selector(d.property));
    byte(p as u8);
    let mut params = [0.; 4];
    let mut count = 0;
    let mut position = 0;
    let mut stops = &[][..];
    let kind = match &d.timing {
        T::Easing(E::Linear) => 0,
        T::Easing(E::Ease) => 1,
        T::Easing(E::EaseIn) => 2,
        T::Easing(E::EaseOut) => 3,
        T::Easing(E::EaseInOut) => 4,
        T::Easing(E::CubicBezier { x1, y1, x2, y2 }) => {
            params = [*x1, *y1, *x2, *y2];
            5
        }
        T::Easing(E::Steps {
            count: n,
            position: s,
        }) => {
            count = *n as u32;
            position = *s as u8;
            6
        }
        T::Easing(E::PiecewiseLinear(v)) => {
            stops = v;
            7
        }
        T::Spring(c) => {
            params = [c.stiffness, c.damping, c.mass, 0.];
            8
        }
    };
    byte(kind);
    word(count);
    byte(position);
    number(d.duration);
    number(d.delay);
    for x in params {
        number(x)
    }
    word(stops.len() as u32);
    for x in stops {
        number(x.input);
        number(x.output);
    }
    let e = d.validate().err();
    byte(code(e));
    byte(d.is_finite() as u8);
    byte(d.starts() as u8);
    text(&e.map_or(String::new(), |x| x.to_string()));
    if kind == 8 && e.is_none() {
        let g = d.governing(p);
        if let T::Easing(E::PiecewiseLinear(stops)) = g.timing {
            word(stops.len() as u32);
            number(g.duration);
            for stop in stops {
                number(stop.input);
                number(stop.output);
            }
        } else {
            word(0);
        }
    } else {
        word(u32::MAX);
    }
    println!();
}
fn list(ds: &Transitions, p: P) {
    byte(2);
    byte(p as u8);
    byte(ds.0.len() as u8);
    byte(
        ds.matching(p)
            .and_then(|x| ds.0.iter().position(|y| std::ptr::eq(x, y)))
            .map_or(255, |i| i as u8),
    );
    byte(code(ds.validate().err()));
    byte(ds.is_finite() as u8);
    for d in &ds.0 {
        byte(selector(d.property));
        byte(code(d.validate().err()));
        byte(d.is_finite() as u8);
    }
    println!();
}
fn run(
    kind: u8,
    delay: f64,
    origin: Value,
    to: Value,
    v: Value,
    factor: f64,
    pending: Option<f64>,
    clock: f64,
    frames: bool,
) {
    use private::{TimingFunction as F, Transition, TransitionProperty as Prop};
    let timing = match kind {
        0 => F::Easing(E::Linear),
        1 => F::Easing(E::Ease),
        6 => F::Easing(E::Steps {
            count: 4,
            position: StepPosition::JumpEnd,
        }),
        8 => F::Spring(S::default()),
        _ => unreachable!(),
    };
    let d = Transition {
        property: Prop::All,
        duration: if kind == 8 { 0. } else { 0.4 },
        delay,
        timing,
    };
    let start = 0.125;
    let adjusted = Value::rgba8(12, 76, 255, 229);
    let mut r = Running::start(&d, origin, to, v, start, adjusted, factor);
    r.pending = pending;
    let (duration, speed) = match &r.curve {
        Curve::Easing { duration, .. } => (*duration, Value::ZERO),
        Curve::Spring {
            settle, velocity, ..
        } => (*settle, *velocity),
    };
    byte(3);
    byte(kind);
    byte(pending.is_some() as u8);
    byte(frames as u8);
    for x in [
        d.duration,
        delay,
        start,
        factor,
        pending.unwrap_or(0.),
        clock,
    ] {
        number(x);
    }
    for x in [
        origin,
        to,
        v,
        adjusted,
        r.from,
        r.to,
        r.reversing_adjusted_start,
        speed,
    ] {
        value(x);
    }
    for x in [
        r.start,
        duration,
        r.start_at(clock),
        r.end_at(clock),
        r.end_time(),
        r.easing_progress(clock),
    ] {
        number(x);
    }
    let s = r.sample(clock);
    value(s.value);
    value(s.velocity);
    byte(s.done as u8);
    if frames {
        if let Some((length, values)) = r.spring_frames() {
            word(values.len() as u32);
            number(length);
            for x in values {
                value(x);
            }
        } else {
            word(0);
        }
    }
    println!();
}
fn main() {
    let mut props = P::ALL.to_vec();
    props.extend([P::Layout, P::D]);
    selectors(&props);
    for s in include!("transition_inputs.rs") {
        if let Ok(ds) = Transitions::parse(s) {
            for d in &ds.0 {
                declaration(d, P::Translate);
            }
            list(&ds, P::Opacity);
        }
    }
    let mut ds = Transitions::initial();
    for i in 0..=9 {
        for &p in &props {
            list(&ds, p);
        }
        let mut d = D::new(
            match i % 4 {
                0 => Selector::BorderColor,
                1 => Selector::Property(P::BoxShadow),
                2 => Selector::Property(P::Opacity),
                _ => Selector::All,
            },
            0.35,
            T::Easing(E::Ease),
        );
        if i == 3 {
            d.delay = f64::NAN;
        }
        if i == 5 {
            d.duration = -1.;
        }
        ds.0.push(d);
    }
    list(&Transitions::NONE, P::Color);
    for timing in [
        T::Easing(E::Ease),
        T::Easing(E::Steps {
            count: 0,
            position: StepPosition::JumpEnd,
        }),
        T::Spring(S::default()),
        T::Spring(S {
            mass: 0.,
            ..S::default()
        }),
    ] {
        for (duration, delay) in [
            (0., 0.),
            (-1., 1.),
            (0.2, 0.),
            (0., -0.2),
            (f64::NAN, 0.),
            (0., f64::INFINITY),
        ] {
            let d = D {
                property: Selector::All,
                duration,
                delay,
                timing: timing.clone(),
            };
            declaration(&d, P::Color);
            declaration(&d, P::Translate);
        }
    }
    let mut seed = 512u32;
    for kind in [0, 1, 6, 8] {
        for i in 0..50 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let t = (seed as f64) / 2e9 - 0.2;
            let from = if i == 0 {
                Value::ZERO
            } else {
                Value::rgba8(20, 102, 236, 221)
            };
            let to = match i % 4 {
                0 => Value::ZERO,
                1 => Value::oklab(0.8, -0.3, 0.1, 0.9),
                _ => Value::four(5., -20., 2.5, -30.),
            };
            let v = if i == 0 {
                Value::ZERO
            } else {
                Value::new(120., -43.)
            };
            let factor = [0., 0.32, 1.][i % 3];
            let delay = if kind != 8 && i % 2 == 0 { -0.1 } else { 0.25 };
            let clock = match i % 7 {
                0 => 0.1,
                1 => 0.375,
                2 => 0.42,
                3 => 10.,
                _ => t,
            };
            run(
                kind,
                delay,
                from,
                to,
                v,
                factor,
                (i % 5 == 3).then_some(0.4),
                clock,
                i < 4,
            );
        }
    }
}

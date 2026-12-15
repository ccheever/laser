extern crate stock as exact_motion;
use stock::animation::{AnimationError, Keyframe};
use stock::{
    Animation, Animations, Direction, Easing, FillMode, Keyframes, Property, StepPosition,
    Value,
};
include!("anim_rows.rs");
include!("animation_cases.rs");

fn b(x: u8) {
    print!("{x:02x}");
}
fn u(x: u32) {
    print!("{:08x}", x.swap_bytes());
}
fn f(x: f64) {
    print!(
        "{:016x}",
        (if x.is_nan() { f64::NAN } else { x })
            .to_bits()
            .swap_bytes()
    );
}
fn v(x: Value) {
    for y in x.components() {
        f(y)
    }
    f(x.oklab as u8 as f64);
}
fn text(s: &str) {
    u(s.len() as u32);
    for c in s.bytes() {
        b(c);
    }
}
fn number(x: Option<f64>) {
    b(x.is_some() as u8);
    f(x.unwrap_or_default());
}
fn status(e: AnimationError) -> u32 {
    use AnimationError::*;
    match e {
        TooMany => 1,
        TooManyKeyframes => 2,
        TooManyValues => 3,
        Repeated(p) => 30 + p as u32,
        NonFinite(s) => {
            20 + [
                "duration",
                "delay",
                "iteration count",
                "keyframe offset",
                "keyframe value",
            ]
            .iter()
            .position(|&x| x == s)
            .unwrap() as u32
        }
        NegativeDuration => 6,
        NegativeCount => 7,
        OffsetOutOfRange => 8,
        Unordered => 9,
        ValueShape => 10,
        Easing(e) => 101 + e as u32,
        HalfShadow => 12,
        DarkWithoutLight(p) => 60 + p as u32,
        AxesDiffer => 14,
        Endless => 15,
    }
}
fn record(a: &Animation, t: f64, p: Property, under: Value, dark: bool) {
    let rows = Rows::new(&a.keyframes, &a.easing);
    b(0);
    b(p as u8);
    b(dark as u8);
    b(a.direction as u8);
    b(a.fill as u8);
    b(a.paused as u8);
    b(a.keyframes.0.len() as u8);
    b(0);
    u(rows.values.len() as u32);
    u(rows.curves.len() as u32);
    f(t);
    f(a.delay);
    f(a.duration);
    f(a.iterations);
    v(under);
    for x in rows
        .frames
        .into_iter()
        .chain(rows.values)
        .chain(rows.curves)
    {
        f(x);
    }
    let error = a.validate().err();
    u(error.map_or(0, status));
    b(a.is_finite() as u8);
    if let Some(e) = error {
        text(&e.to_string());
        println!();
        return;
    }
    f(a.active_duration());
    f(a.end_time());
    b(a.phase(t) as u8);
    number(a.directed_progress(t));
    let sample = a.sample_in(t, p, under, dark);
    b(sample.is_some() as u8);
    v(sample.unwrap_or_default());
    v(a.value_at(0.37, p, under, dark));
    number(a.next_change(t, p, under, dark));
    let props = a.keyframes.properties();
    u(props.into_iter().fold(0, |m, p| m | (1 << p as u8)));
    let track = a.keyframes.track(p, under, dark, &a.easing);
    u(track.len() as u32);
    for (off, _, value) in track {
        f(off);
        v(value);
    }
    println!();
}
trait Observe {
    fn capture(&self, t: f64, p: Property, under: Value) -> Option<Value>;
    fn capture_next(&self, t: f64, p: Property, under: Value, dark: bool) -> Option<f64>;
}
impl Observe for Animation {
    fn capture(&self, t: f64, p: Property, under: Value) -> Option<Value> {
        record(self, t, p, under, false);
        self.sample(t, p, under)
    }
    fn capture_next(&self, t: f64, p: Property, under: Value, dark: bool) -> Option<f64> {
        record(self, t, p, under, dark);
        self.next_change(t, p, under, dark)
    }
}
fn list(l: Vec<Animation>) {
    let a = Animations(l);
    b(1);
    u(a.0.len() as u32);
    for v in &a.0 {
        u(v.validate().err().map_or(0, status));
        f(v.end_time());
        b(v.paused as u8);
        u(v.keyframes
            .properties()
            .into_iter()
            .fold(0, |m, p| m | (1 << p as u8)));
    }
    u(a.validate().err().map_or(0, status));
    u(a.validate_ending().err().map_or(0, status));
    b(a.is_finite() as u8);
    f(a.end_time());
    u(a.properties()
        .into_iter()
        .fold(0, |m, p| m | (1 << p as u8)));
    println!();
}
fn frame(offset: f64, values: Vec<(Property, Value)>) -> Keyframe {
    Keyframe {
        offset,
        easing: None,
        values,
        dark: vec![],
    }
}
fn main() {
    cases::run();
    for wire in 0..=255 {
        b(2);
        b(wire);
        text(Direction::from_wire(wire).map_or("", Direction::name));
        text(FillMode::from_wire(wire).map_or("", FillMode::name));
        println!();
    }
    let mut seed = 993u32;
    let p = Property::Opacity;
    let base = Value::scalar(0.75);
    let mut a = Animation {
        duration: 1.,
        delay: 0.25,
        iterations: 2.5,
        fill: FillMode::Both,
        ..Animation::default()
    };
    let mut mid = frame(0.4, vec![(p, Value::scalar(0.6))]);
    mid.easing = Some(Easing::Steps {
        count: 4,
        position: StepPosition::JumpNone,
    });
    let mut twin = mid.clone();
    twin.values[0].1 = Value::scalar(0.9);
    let mut end = frame(0.85, vec![(p, Value::scalar(0.1))]);
    end.easing = Some(Easing::EaseInOut);
    a.keyframes = Keyframes(vec![mid, twin, end].into());
    for i in 0..96 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        a.direction = Direction::from_wire((i % 4) as u8).unwrap();
        a.fill = FillMode::from_wire(((i / 4) % 4) as u8).unwrap();
        a.paused = i % 17 == 0;
        record(&a, seed as f64 / 1.1e9 - 0.25, p, base, false);
    }
    a.paused = false;
    for t in [0., 0.25, 1., 2.75, 50., f64::NAN, f64::INFINITY] {
        record(&a, t, p, base, false);
    }
    let mut c = frame(0., vec![(Property::Color, Value::rgba8(0, 0, 255, 255))]);
    c.dark.push((Property::Color, Value::rgba8(255, 0, 0, 255)));
    a.keyframes = Keyframes(vec![c.clone()].into());
    for dark in [false, true] {
        record(
            &a,
            0.5,
            Property::Color,
            Value::rgba8(12, 80, 255, 255),
            dark,
        );
    }
    let mut variants = vec![Animation::default(), a.clone()];
    for (duration, delay, count) in [
        (0., 0., f64::INFINITY),
        (1., -1., f64::INFINITY),
        (0.5, 0., 0.),
        (1., 0., -1.),
        (-1., 0., 1.),
        (f64::NAN, 0., 1.),
        (0., f64::NAN, 1.),
        (1., 1., f64::NAN),
    ] {
        let other = Animation {
            duration,
            delay,
            iterations: count,
            ..a.clone()
        };
        record(&other, 0.5, Property::Color, base, true);
        variants.push(other);
    }
    let axis = Property::FontVariationSettings;
    let mut dark = c.clone();
    dark.dark[0].0 = Property::Opacity;
    let mut missing = c.clone();
    missing.values.clear();
    for fs in [
        vec![frame(f64::NAN, vec![])],
        vec![frame(1.1, vec![])],
        vec![frame(0.6, vec![]), frame(0.4, vec![])],
        vec![frame(0., vec![(p, base); 35])],
        vec![frame(0., vec![(p, base); 2])],
        vec![frame(0., vec![(p, Value::scalar(f64::NAN))])],
        vec![frame(0., vec![(p, Value::new(1., 2.))])],
        vec![frame(0., vec![(Property::BoxShadow, Value::ZERO)])],
        vec![dark],
        vec![missing],
        vec![frame(0., vec![(axis, Value::axis(123, 2.)); 2])],
        vec![
            frame(
                0.,
                vec![(axis, Value::axis(321, 22.)), (axis, Value::axis(123, 20.))],
            ),
            frame(0.25, vec![(axis, Value::axis(124, 3.))]),
        ],
        vec![c; 33],
    ] {
        let other = Animation {
            keyframes: Keyframes(fs.into()),
            ..a.clone()
        };
        record(&other, 0.5, p, base, false);
        variants.push(other);
    }
    for other in variants {
        list(vec![a.clone(), other]);
    }
    list(vec![]);
    list(vec![a.clone(); 9]);
    a.paused = true;
    list(vec![a]);
}

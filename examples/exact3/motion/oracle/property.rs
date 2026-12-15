use std::cell::RefCell;
use stock::{Property, Value};

fn word(n: u64) {
    print!("{:016x}", n.swap_bytes());
}
fn scalar(x: f64) {
    word(if x.is_nan() {
        f64::NAN.to_bits()
    } else {
        x.to_bits()
    });
}
fn value(x: Value) {
    for v in x.components() {
        scalar(v)
    }
    word(x.oklab as u64);
}
fn lookup(x: Option<Property>) -> u64 {
    x.map_or(u32::MAX as u64, |p| p as u64)
}
fn name(s: &str) {
    word(s.len() as u64);
    for v in s
        .as_bytes()
        .iter()
        .copied()
        .chain(std::iter::repeat(0))
        .take(32)
    {
        print!("{v:02x}");
    }
    word(lookup(Property::from_name(s)));
    word(lookup(Property::from_author_name(s)));
}
fn property(p: Property, wire: u8) {
    word(0);
    word(p as u64);
    word(wire as u64);
    word(lookup(Property::from_wire(wire)));
    word(p.springs() as u64);
    word(p.is_color() as u64);
    word(p.components() as u64);
    word(p.identity().is_some() as u64);
    value(p.identity().unwrap_or_default());
    name(p.name());
    name(p.css_name());
    name(["", "Opacity", "cx ", "füll", "\0", "all"][wire as usize % 6]);
    word(Property::PAINT[(wire as usize) % Property::PAINT.len()] as u64);
    println!();
}
fn sample(a: Value, b: Value, t: f64, tag: u32, p: Property) {
    word(1);
    value(a);
    value(b);
    scalar(t);
    word(tag as u64);
    word(p as u64);
    value(Value::scalar(a.x));
    value(Value::new(a.x, a.y));
    value(Value::four(a.x, a.y, a.z, a.w));
    value(Value::axis(tag, t));
    word(a.axis_tag() as u64);
    value(Value::oklab(a.x, a.y, a.z, a.w));
    value(Value::rgba(a.x, a.y, a.z, a.w));
    let [r, g, blue, alpha] = tag.to_be_bytes();
    value(Value::rgba8(r, g, blue, alpha));
    word(u32::from_be_bytes(a.to_rgba8()) as u64);
    value(a.to_oklab());
    let (linear, alpha) = a.linear_srgb();
    for x in linear {
        scalar(x)
    }
    scalar(alpha);
    for x in a.straight() {
        scalar(x)
    }
    word(a.is_finite() as u64);
    word(a.same(b) as u64);
    word(a.fits(p) as u64);
    value(a.lerp(b, t));
    value(a + b);
    value(a - b);
    let calls = RefCell::new(vec![]);
    value(a.map(|x| {
        calls.borrow_mut().push(x);
        x * 3.
    }));
    value(a.zip(b, |x, y| {
        calls.borrow_mut().extend([x, y]);
        x - y * 2.
    }));
    for x in calls.into_inner() {
        scalar(x)
    }
    println!();
}
fn main() {
    let mut props = Property::ALL.to_vec();
    props.extend([Property::Layout, Property::D]);
    for wire in 0..=255 {
        property(props[wire as usize % props.len()], wire);
    }
    let special = [
        Value::ZERO,
        Value::scalar(-0.),
        Value::scalar(0.75),
        Value::rgba(0.1, 0.9, 0.5, 0.9),
        Value::rgba8(255, 0, 0, 255),
        Value::axis(0x77676874, 700.),
        Value::oklab(0.5, 0.25, -0.3, 0.7),
        Value::four(2., 0., -50., 1.1),
        Value::four(f64::NAN, 1e14, f64::NEG_INFINITY, 0.),
    ];
    for (i, &a) in special.iter().enumerate() {
        for (j, &b) in special.iter().enumerate() {
            sample(a, b, 0.5, 0x77647468, props[(i * 9 + j) % props.len()]);
        }
    }
    let mut state = 32901u64;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 32) as u32
    };
    for i in 0..128 {
        let tag = next();
        let [r, g, b, a] = tag.to_be_bytes();
        let x = Value::rgba8(r, g, b, a);
        let y = Value::oklab(
            next() as f64 / 4e9,
            (next() as i32) as f64 / 5e9,
            (next() as i32) as f64 / 5e9,
            next() as f64 / 4e9,
        );
        let t = next() as f64 / 2e9;
        let p = props[i % props.len()];
        sample(x, y, t, tag, p);
        sample(y, x, t, tag, p);
    }
}

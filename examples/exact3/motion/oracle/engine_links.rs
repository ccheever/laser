use stock::{Change, Engine, EngineError, EngineLinks, Property, Value};
fn byte(c: u8) {
    print!("{c:02x}")
}
fn double(x: f64) {
    print!("{:016x}", x.to_bits().swap_bytes())
}
fn value(c: u8) -> Value {
    let mut v = Value::ZERO;
    match c {
        1 => v.x = 1.,
        2 => v.x = -0.,
        3 => v.y = 1.,
        4 => v.oklab = true,
        5 => v.x = f64::INFINITY,
        6 => v.w = f64::NAN,
        7 => v.z = 0.25,
        8 => v.x = 3.5,
        _ => (),
    }
    v
}
fn run(p: Property, cases: &[(u8, u8)]) {
    let mut engine = Engine::linked(&EngineLinks::SETTLE);
    let mut prior = 255;
    for &(v, speed) in cases {
        let change = Change {
            node: 7,
            property: p,
            value: value(v),
            velocity: (speed != 255).then(|| value(speed)),
        };
        let status = match engine.observe(change) {
            Err(EngineError::NonFinite) => 1,
            Err(EngineError::InvalidValueShape) => 2,
            Ok(()) => match engine.frame().len() {
                0 => 0,
                1 if prior == 255 => 4,
                1 => 3,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        byte(1);
        byte(p as u8);
        byte(v);
        byte(speed);
        byte(prior);
        byte(status);
        println!();
        if status >= 3 {
            prior = v
        }
        assert_eq!(engine.value(7, p), (prior != 255).then(|| value(prior)));
    }
}
fn main() {
    let tables: [&[u8]; 2] = include!("engine_routes.rs");
    for (mode, links) in [&EngineLinks::ALL, &EngineLinks::SETTLE]
        .into_iter()
        .enumerate()
    {
        byte(0);
        byte(mode as u8);
        let name = format!("{links:?}");
        byte(name.len() as u8);
        for c in name.bytes() {
            byte(c)
        }
        for &tag in tables[mode] {
            byte(tag)
        }
        println!();
    }
    run(Property::Opacity, &[(1, 255), (0, 255), (0, 255)]);
    let mut engine = Engine::linked(&EngineLinks::SETTLE);
    for t in [2., 1., 2., 2.5, f64::INFINITY, f64::NAN, 0., 100.] {
        byte(2);
        double(engine.now());
        double(t);
        byte(match engine.advance(t) {
            Ok(()) => 0,
            Err(EngineError::NonFinite) => 1,
            Err(EngineError::ClockWentBackwards) => 2,
            _ => unreachable!(),
        });
        double(engine.now());
        println!();
    }
    let mut seed = 831u32;
    for p in Property::ALL
        .into_iter()
        .chain([Property::Layout, Property::D])
    {
        let mut rows = vec![
            (0, 255),
            (2, 255),
            (4, 255),
            (1, 5),
            (0, 3),
            (0, 255),
            (5, 1),
            (1, 255),
        ];
        for _ in 0..32 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            rows.push(((seed % 9) as u8, ((seed >> 9) % 9) as u8));
        }
        run(p, &rows);
    }
}

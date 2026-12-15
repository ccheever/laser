use exact_data_seam::Value;
fn main() {
    queries();
    for x in [f64::INFINITY, f64::NEG_INFINITY] {
        let board = Value::list(vec![Value::record(vec![
            Value::Unit,
            Value::Unit,
            Value::Unit,
            Value::Unit,
            Value::Number(x),
        ])]);
        let result = caltrain_data::map::train_progress(&board, x).unwrap();
        println!(
            "ct_progress(at: f64_from_bits(0x{:x}), now: f64_from_bits(0x{:x}))=={result:?}",
            x.to_bits(),
            x.to_bits()
        );
    }
    drawing();
    let mut seed = 42u32;
    for at in [1000., 1800000., 1200000., 3000000.] {
        let board = Value::list(
            vec![1000., at]
                .into_iter()
                .map(|t| {
                    Value::record(vec![
                        Value::Unit,
                        Value::Unit,
                        Value::Unit,
                        Value::Unit,
                        Value::Number(t),
                    ])
                })
                .collect(),
        );
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        for now in [600000., 1800000., at, at + 1., (seed % 1800000) as f64] {
            let result = caltrain_data::map::train_progress(&board, now).unwrap_or(-1.);
            println!("ct_progress(at: {at:?}, now: {now:?})=={result:?}");
        }
    }
}
include!("adapter/wire.rs");
use exact_data_seam::{DataError, DataSource};
fn bytes(b: &[u8]) -> String {
    b.iter().map(|x| format!("\\x{x:02x}")).collect()
}
fn queries() {
    use Value::{Number as N, Unit as U};
    let loc = |a, b| Value::record(vec![N(a), N(b)]);
    let zero = || loc(0., 0.);
    let s = |x: &str| Value::str(x);
    let day = caltrain_data::DAY_START_MS;
    let mut cases = vec![
        ("defaultLocation", vec![]),
        ("defaultLocation", vec![U]),
        ("stations", vec![]),
        ("stations", vec![loc(91., 0.)]),
        ("stations", vec![loc(f64::NAN, 0.)]),
        ("stations", vec![loc(0., 181.)]),
        ("stations", vec![loc(37.3947, -122.0763)]),
        ("nearest", vec![zero()]),
        ("nearest", vec![zero(), s("3")]),
        ("station", vec![s("mv"), zero(), U]),
        ("station", vec![s("unknown"), zero()]),
        ("station", vec![U, U]),
        ("board", vec![s("mv"), s("north")]),
        ("board", vec![s("mv"), s("east"), N(day)]),
        ("board", vec![s("mv"), s("north"), N(f64::NAN)]),
        ("board", vec![s("mv"), U, U]),
        ("search", vec![s("san"), U]),
        ("search", vec![s("SaN"), zero()]),
        ("search", vec![s("日"), zero()]),
        ("nextTrains", vec![U]),
        ("nextTrains", vec![N(day + 9. * 3600000.)]),
        ("nextTrains", vec![N(-1.)]),
        ("other", vec![U]),
    ];
    for t in [-86400000., 0., 9007199254740992., 1e24, f64::MAX, f64::NAN] {
        cases.push(("nextTrains", vec![N(t)]));
    }
    for n in [-1., 1.5, f64::INFINITY, 10., 0., 3., 9.] {
        cases.push(("nearest", vec![zero(), N(n)]))
    }
    for id in ["sf", "mv", "sj", "22nd", "bad"] {
        cases.push(("station", vec![s(id), loc(37.5, -122.)]));
        for dir in ["north", "south"] {
            for t in [0., 43200000., 86400000.] {
                cases.push(("board", vec![s(id), s(dir), N(day + t)]));
            }
        }
    }
    for (src, args) in cases {
        let mut a = vec![];
        for v in &args {
            encode(v, &mut a)
        }
        let mut b = vec![];
        match caltrain_data::Caltrain.query(src, &args) {
            Ok(v) => encode(&v, &mut b),
            Err(e) => {
                let (tag, msg) = match e {
                    DataError::BadArguments(m) => (8, m),
                    DataError::Unavailable(m) => (9, m),
                    DataError::UnknownSource(m) => (10, m),
                    _ => unreachable!(),
                };
                b.push(tag);
                encode(&s(&msg), &mut b)
            }
        }
        let hash = b
            .iter()
            .fold(0u32, |h, x| h.wrapping_mul(31).wrapping_add(*x as u32));
        println!(
            "ct_case(src: b\"{src}\", a: b\"{}\", n: {}, expected: {hash})",
            bytes(&a),
            b.len()
        );
    }
}
fn drawing() {
    use exact_data_seam::exact_canvas::{list, Context2d, Frame};
    let frame = Frame {
        width: 300.,
        height: 160.,
        scale: 2.,
        pixel_width: 600,
        pixel_height: 320,
        ..Default::default()
    };
    let st = |id: &str| {
        Value::record(vec![
            Value::str(id),
            Value::str(id),
            Value::Number(1.),
            Value::Number(0.),
        ])
    };
    let train = Value::record(vec![
        Value::str("next"),
        Value::Number(1.),
        Value::str("Local"),
        Value::str("San Francisco"),
        Value::Number(1200000.),
    ]);
    for (ids, choice) in [
        (vec![st("a"), st("b")], "a"),
        (vec![], "a"),
        (vec![st("x")], "y"),
        (vec![st("a")], "a"),
    ] {
        let args = vec![
            Value::list(ids),
            Value::str(choice),
            Value::list(vec![train.clone()]),
            Value::Number(600000.),
            Value::Number(16.),
        ];
        for bad in [None, Some(0), Some(1), Some(3), Some(4), Some(5)] {
            let mut args = args.clone();
            if let Some(i) = bad {
                if i == 5 {
                    args.pop();
                } else {
                    args[i] = Value::Unit;
                }
            }
            let ctx = Context2d::new();
            let mut a = vec![];
            for v in &args {
                encode(v, &mut a)
            }
            let result = caltrain_data::map::draw(&args, &ctx, &frame);
            let mut b = vec![];
            match result {
                Err(e) => encode(&Value::str(&e.to_string()), &mut b),
                Ok(false) => {
                    let lists = ctx.take_lists();
                    let mut rows = vec![];
                    let mut color = String::new();
                    for r in list::records(&lists[0]).unwrap() {
                        if r.op.name() == "FillColor" {
                            color = format!(
                                "#{:02x}{:02x}{:02x}",
                                (r.at(0)).round() as u8,
                                (r.at(1)).round() as u8,
                                (r.at(2)).round() as u8
                            );
                            continue;
                        }
                        rows.push(Value::record(vec![
                            Value::str(&color),
                            Value::Number(r.at(0)),
                            Value::Number(r.at(1)),
                            Value::Number(r.at(2)),
                            Value::Number(r.at(3)),
                        ]));
                    }
                    encode(&Value::list(rows), &mut b);
                }
                _ => unreachable!(),
            }
            println!(
                "ct_draw_case(a: b\"{}\", expected: b\"{}\")",
                bytes(&a),
                bytes(&b)
            );
        }
    }
}

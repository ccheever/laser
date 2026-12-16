use exact_data_seam::Value;
fn main() {
    queries();
    let mut data = caltrain_data::Caltrain;
    let mut b = vec![];
    let (surf, arity) = data.canvas_surfaces().pop().unwrap();
    encode(
        &Value::record(vec![
            Value::str(data.app_id()),
            Value::str(&surf),
            Value::Number(arity as f64),
        ]),
        &mut b,
    );
    println!("ct_metacase(expected: b\"{}\")", bytes(&b));
    for (a, b) in [
        ((-19.9, -121.), (37.3947, -122.0763)),
        ((0., 0.), (0., 0.)),
        ((37.7765, -122.3947), (37.3947, -122.0763)),
        ((90., 0.), (-90., 0.)),
        ((0., 0.), (0., 180.)),
        ((37.3947, -122.0763), (37.39470001, -122.0763)),
    ] {
        let d = caltrain_math_oracle::distance(a, b);
        // Through the adapter the line prints the adapter's distance, so the
        // replay compares it with the oracle's line instead of asserting.
        #[cfg(through_k)]
        let d = caltrain_data::distance_m(a, b);
        println!(
            "f64_to_bits(ct_distance(a: {:?},b: {:?},c: {:?},d: {:?}))==0x{:x}",
            a.0,
            a.1,
            b.0,
            b.1,
            d.to_bits()
        );
    }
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
    for i in -32..=32 {
        let v = i as f64 / 32.;
        let arg = v * std::f64::consts::PI;
        let a = (v * 90., v * 175.);
        let b = (37.3947, -122.0763);
        let d = caltrain_math_oracle::distance(a, b);
        // Through the adapter the line prints the adapter's distance, so the
        // replay compares it with the oracle's line instead of asserting.
        #[cfg(through_k)]
        let d = caltrain_data::distance_m(a, b);
        println!(
            "ct_mathcase(x: 0x{:x},arg: 0x{:x},s: 0x{:x},c: 0x{:x},arc: 0x{:x},dist: 0x{:x})",
            v.to_bits(),
            arg.to_bits(),
            caltrain_math_oracle::sin(arg).to_bits(),
            caltrain_math_oracle::cos(arg).to_bits(),
            caltrain_math_oracle::asin(v).to_bits(),
            d.to_bits()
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
        ("nearest", vec![U, U]),
        ("nearest", vec![loc(90.00001, 0.), N(-1.)]),
        ("nearest", vec![loc(-90.00001, 0.), N(0.)]),
        ("nearest", vec![loc(0., -180.00001), N(9.)]),
        ("nearest", vec![loc(0., 180.00001), N(10.)]),
        ("station", vec![s("unknown"), U]),
        ("board", vec![U, U, U]),
        ("board", vec![s("unknown"), s("east"), U]),
        ("board", vec![s("unknown"), s("east"), N(day)]),
        ("search", vec![U, U]),
        // The San Francisco and 22nd Street distances tie at this coordinate.
        // Asking for all nine stations exposes a reversal of their stable order.
        ("nearest", vec![loc(16.505399501226634, -180.), N(9.)]),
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
    for t in [
        -43200000.,
        -86400000.,
        0.,
        9007199254740992.,
        1e24,
        f64::MAX,
        f64::NAN,
    ] {
        cases.push(("nextTrains", vec![N(t)]));
        if t.is_finite() {
            println!(
                "f64_to_bits(ct_today(now: f64_from_bits(0x{:x})))==0x{:x}",
                t.to_bits(),
                (t.div_euclid(86400000.) * 86400000.).to_bits()
            );
        }
    }
    for (x, y) in [
        (90., 180.),
        (-90., -180.),
        (0., -180.),
        (-90., 180.),
        (0., 180.),
    ] {
        cases.push(("stations", vec![loc(x, y)]));
    }
    cases.push((
        "search",
        vec![s("this query has more than thirty two bytes"), zero()],
    ));
    // Location shapes with in-range numbers, so only the shape check can refuse,
    // and an empty search, which matches every station.
    let list = |a, b| Value::List(vec![N(a), N(b)].into());
    for location in [
        Value::record(vec![N(1.), N(2.), N(3.)]),
        Value::record(vec![N(1.)]),
        Value::record(vec![]),
        list(37.5, -122.),
        N(37.5),
        s("37.5,-122"),
    ] {
        cases.push(("stations", vec![location.clone()]));
        cases.push(("nearest", vec![location.clone(), N(3.)]));
        cases.push(("station", vec![s("mv"), location]));
    }
    cases.push(("search", vec![s(""), zero()]));
    cases.push(("search", vec![s("a"), zero()]));
    cases.push(("board", vec![s("sf"), s("south"), N(day + 300. * 60000.)]));
    cases.push(("nextTrains", vec![N(day + 248. * 60000.)]));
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
    let ctx = Context2d::new();
    let e = caltrain_data::Caltrain
        .draw_2d("other", &[], &ctx, &frame)
        .unwrap_err();
    let mut b = vec![];
    encode(&Value::str(&e.to_string()), &mut b);
    println!("ct_othercase(expected: b\"{}\")", bytes(&b));
    for board in [
        Value::Unit,
        Value::list(vec![
            Value::Unit,
            Value::record(vec![]),
            Value::list(vec![Value::Unit]),
            train.clone(),
        ]),
        Value::list(vec![train.clone()]),
        // Entries that are not five-field departures are skipped by Rust,
        // whatever bytes follow them.
        Value::list(vec![Value::Number(1300000.), train.clone()]),
        Value::list(vec![Value::str("x"), train.clone()]),
        Value::list(vec![
            Value::record(vec![Value::Unit, Value::Unit, Value::Number(1300000.)]),
            train.clone(),
        ]),
        Value::list(vec![
            Value::record(vec![Value::Unit, Value::Unit, Value::Unit, Value::Unit, Value::Unit]),
            train.clone(),
        ]),
        Value::list(vec![
            Value::list(vec![Value::Unit, Value::Unit, Value::Unit, Value::Unit, Value::Number(1250000.)]),
            train.clone(),
        ]),
    ] {
        let mut b = vec![];
        encode(&board, &mut b);
        for t in [0., 1200000., 1200001., 1250000.] {
            let v = caltrain_data::map::train_progress(&board, t).unwrap_or(-1.);
            println!("ct_progress_of(a: b\"{}\",now: {t:?})=={v:?}", bytes(&b));
        }
    }
    for (ids, choice) in [
        (vec![st("a"), st("b"), st("a")], "a"),
        (
            vec![
                Value::Unit,
                Value::record(vec![Value::Number(1.)]),
                st("a"),
                st("b"),
            ],
            "b",
        ),
        (vec![st("a"), st("b")], "a"),
        (vec![Value::record(vec![]), st("a"), st("b")], "a"),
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
        // Some(6) moves the clock 20 minutes before the train: progress is exactly 0.
        for bad in [None, Some(0), Some(1), Some(3), Some(4), Some(5), Some(6)] {
            let mut args = args.clone();
            if let Some(i) = bad {
                if i == 6 {
                    args[3] = Value::Number(0.);
                } else if i == 5 {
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
            // Half the draws go through the data source's surface entry, so
            // its "map" branch is probed like map::draw (R9, audit F2).
            let result = if bad.map_or(true, |i| i % 2 == 0) {
                caltrain_data::Caltrain.draw_2d("map", &args, &ctx, &frame)
            } else {
                caltrain_data::map::draw(&args, &ctx, &frame)
            };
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
    // '#adapter' lines are read only through the adapter. They show the
    // answer for each unknown surface without a panic, after the map draws,
    // so the answer swap of the adapter probe has another answer to give.
    let ctx = Context2d::new();
    for surface in ["other", "plot"] {
        let shown = match caltrain_data::Caltrain.draw_2d(surface, &[], &ctx, &frame) {
            Ok(drawn) => format!("ok {drawn}"),
            Err(e) => format!("err {e}"),
        };
        println!("#adapter draw_2d {surface} {shown}");
    }
}

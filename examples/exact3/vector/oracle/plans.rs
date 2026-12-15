include!("lower.rs");
include!("output.rs");
use exact_vector::{lower::lower_plan, record::*};
fn words(v: &[u32]) -> Vec<u8> {
    v.iter().flat_map(|w| w.to_le_bytes()).collect()
}
fn segments(segs: &[Seg]) -> Vec<u32> {
    let mut a = vec![u32::try_from(segs.len()).expect("length exceeds u32")];
    for s in segs {
        match *s {
            Seg::Move(x, y) => a.extend([0, x.to_bits(), y.to_bits()]),
            Seg::Line(x, y) => a.extend([1, x.to_bits(), y.to_bits()]),
            Seg::Cubic(x, y, b, c, d, e) => {
                a.push(2);
                a.extend([x, y, b, c, d, e].map(f32::to_bits));
            }
            Seg::Close => a.push(3),
        }
    }
    a
}
fn paint(p: Paint) -> [u32; 3] {
    match p {
        Paint::None => [0, 0, 0],
        Paint::Current => [1, 0, 0],
        Paint::Row(i) => [4, i as u32, 0],
        Paint::Color { light, dark } => [3, light, dark],
    }
}
fn geometry(g: &Geometry) -> (u32, Vec<u32>) {
    match *g {
        Geometry::Path(ref s) => (1, segments(s)),
        Geometry::Ellipse { cx, cy, rx, ry } => (2, [cx, cy, rx, ry].map(f32::to_bits).to_vec()),
        Geometry::Rect { x, y, w, h, rx, ry } => {
            (3, [x, y, w, h, rx, ry].map(f32::to_bits).to_vec())
        }
    }
}
fn record(r: &Record) -> Vec<u32> {
    let flags = r.view_box.is_some() as u32 + 2 * r.slice as u32 + 4 * r.label.is_some() as u32;
    let mut t = vec![
        flags,
        match r.align {
            Align::None => 0,
            Align::Fit(x, y) => (1 + x + 3 * y) as u32,
        },
        u32::try_from(r.nodes.len()).expect("length exceeds u32"),
        u32::try_from(r.rows.len()).expect("length exceeds u32"),
    ];
    if let Some(v) = r.view_box {
        t.extend(v.map(f32::to_bits));
    }
    if let Some(s) = &r.label {
        t.push(u32::try_from(s.len()).expect("length exceeds u32"));
        t.extend(s.bytes().map(u32::from));
    }
    for n in &r.nodes {
        let (kind, points) = n
            .shape
            .as_ref()
            .map(|s| geometry(&s.geometry))
            .unwrap_or_default();
        t.extend([
            match n.parent {
                Some(65535) => 65536,
                Some(i) => i as u32,
                None => 65535,
            },
            kind,
            n.transform.is_some() as u32,
        ]);
        if let Some(v) = n.transform {
            t.extend(v.map(f32::to_bits));
        }
        t.push(n.opacity.to_bits());
        if let Some(s) = &n.shape {
            t.extend(paint(s.fill));
            t.extend([s.fill_opacity.to_bits(), s.even_odd as u32]);
            t.extend(paint(s.stroke));
            t.extend([
                s.width.to_bits(),
                s.cap as u32,
                s.join as u32,
                s.miter.to_bits(),
                u32::try_from(s.dashes.len()).expect("length exceeds u32"),
            ]);
            t.extend(s.dashes.iter().map(|x| x.to_bits()));
            t.extend([s.dash_offset.to_bits(), s.stroke_opacity.to_bits()]);
            t.extend(points);
        }
    }
    for row in &r.rows {
        t.extend([row.site, row.what as u32]);
    }
    t
}
fn measure(g: &Geometry) {
    let (kind, mut a) = geometry(g);
    a.insert(0, kind);
    let mut expected = vec![estimate_path_length(g).to_bits()];
    expected.extend(segments(&g.segments()));
    emit("geometry", &words(&a), &words(&expected));
}
include!("plan.rs");
fn plan(p: exact_plan::Plan) {
    plan_inputs(&p);
    let (records, rejected) = lower_plan(&p, None);
    let mut a = vec![];
    if !rejected.is_empty() {
        for r in rejected {
            a.extend(r.site.to_le_bytes());
            for s in [r.what, r.fix] {
                a.extend((u32::try_from(s.len()).expect("length exceeds u32")).to_le_bytes());
                a.extend(s.as_bytes());
            }
        }
        emit(
            "refusal",
            &a,
            exact_vector::bake(&p).unwrap_err().as_bytes(),
        );
        return;
    }
    for r in &records {
        let t = record(&r.record);
        let b = encode(&r.record);
        emit("encode", &words(&t), &b);
        for n in &r.record.nodes {
            if let Some(s) = &n.shape {
                measure(&s.geometry)
            }
        }
        a.extend(r.site.to_le_bytes());
        a.extend((u32::try_from(t.len()).expect("length exceeds u32")).to_le_bytes());
        a.extend(words(&t));
    }
    emit("bake", &a, &exact_vector::bake(&p).unwrap());
}
include!("engine.rs");
include!("witnesses.rs");
mod fold_cases {include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../contract/lower/tests/support/fold_cases.rs"));}
include!("fold.rs");
fn main() {
    engine_samples();
    witness_cases();
    family_checks();
    wire_limits_are_refused_before_encoding_and_boundaries_round_trip();
    conditions::exercise();
    shapes::exercise();
    test_arcs();
    templates();
    lower_values();
    numeric();
    overflow();
    for file in [
        "vector/tests/corpus/app.contract",
        "vector/tests/arguments/app.contract",
        "vector/tests/refused/app.contract",
        "apps/apple-vectors/app.contract",
    ] {
        plan(contract::compile_path(std::path::Path::new(file)).unwrap());
    }
    for text in [
 "component App\n  state d = \"M0 0L4 4\"\n  view\n    svg width=24 height=24\n      path d=d\n",
 "component App\n  state on = false\n  view\n    svg width=24 height=24 viewBox=\"0 0 24 24\" color=(on ? \"red\" : \"blue\")\n      rect width=4 height=4 fill=(on ? \"red\" : \"blue\") stroke=\"currentColor\"\n",
 "component App\n  view\n    column\n      svg width=24 height=24\n        path d=\"M0 0 L1 1\"\n      svg width=24 height=24\n        path d=\"M0 0 L1 1\"\n",
 "component App\n  view\n    column\n"
 ]{plan(contract::compile(text).unwrap());}
    for i in 0..32 {
        let x = (i as f32 - 15.) * 1.123;
        measure(&Geometry::Rect {
            x,
            y: 2.,
            w: 4.,
            h: 5.,
            rx: i as f32 / 20.,
            ry: 0.5,
        });
        measure(&Geometry::Ellipse {
            cx: x,
            cy: -3.,
            rx: i as f32 / 4.,
            ry: 5.,
        });
    }
}

fn overflow() {
    // Unread tails are elided after the offending count.
    let base = lower_plan(&contract::compile("component App\n  view\n    svg width=24 height=24\n      path d=\"M0 0 L1 1\" stroke=\"red\"\n").unwrap(),None).0.remove(0).record;
    for count in [65534u32,65535,65536,65537] {
        let mut r = base.clone();
        r.nodes[0].shape.as_mut().unwrap().geometry =
            Geometry::Path(vec![Seg::Close; count as usize]);
        let answer = match try_encode(&r) {
            Ok(_) => u16::try_from(count).unwrap().to_le_bytes().to_vec(),
            Err(msg) => msg.into_bytes(),
        };
        emit("segment_count",&count.to_le_bytes(),&answer);
    }
    for k in 0..7 {
        let mut r = base.clone();
        match k {
            0 => r.nodes.resize(65536, r.nodes[0].clone()),
            1 => r.rows.resize(
                65537,
                Row {
                    site: 0,
                    what: Dynamic::Fill,
                },
            ),
            2 => r.label = Some("x".repeat(65538)),
            3 => r.nodes[0].parent = Some(65535),
            4 => r.nodes[0].shape.as_mut().unwrap().dashes = vec![1.; 256],
            _ => {
                r.nodes[0].shape.as_mut().unwrap().geometry =
                    Geometry::Path(vec![Seg::Close; if k == 5 { 65539 } else { 65536 }])
            }
        }
        let mut data = record(&r);
        data.truncate(512);
        emit(
            "overflow",
            &words(&data),
            try_encode(&r).unwrap_err().as_bytes(),
        );
    }
}

fn templates() {
    for bounds in ["0 0 16 16", "0 0 1 -1", "23 4 1 1"] {
        for (i, paths) in [
            "",
            "L3 0",
            "M0,0",
            "M 1 1L3 4;M10 10H9Z",
            "M0 0;",
            "M0 0 Q20 40 60 80 T90 100",
            "M0,0 A10,10 0 0 1 20,0 Z",
            "M1 2z M0 -1.3e-4l1 2",
            "M0 0 L nope",
        ]
        .iter()
        .enumerate()
        {
            let mut data = vec![(i % 2) as u8, u8::try_from(bounds.len()).expect("length exceeds u8")];
            data.extend(bounds.as_bytes());
            data.extend(paths.as_bytes());
            let mut answer = vec![];
            match exact_vector::lower::template(bounds, paths, i % 2 == 1) {
                Ok(r) => {
                    answer.push(0);
                    answer.extend(words(&record(&r)))
                }
                Err(e) => {
                    answer.push(1);
                    answer.extend(e.as_bytes())
                }
            }
            emit("template", &data, &answer);
        }
    }
}

// Exercise the stock private geometry method using its original source.
// Thin scaffolding supplies the same maps and records unexpected errors.
mod shapes {
    use super::*;
    use std::collections::BTreeMap;
    use svg::{NodeType, PropId, Seg as KSeg, StyleId};
    struct Probe {
        seed: Option<fn(&str) -> String>,
    }
    impl Probe {
        fn refuse(&mut self, _: u32, what: String, _: &str) {
            panic!("{what}")
        }
    }
    include!(env!("SHAPES"));
    include!(env!("PORT_LINE"));
    pub fn convert(s: &KSeg) -> Seg {
        seg(s)
    }
    fn sample(ty: NodeType, args: [Option<f32>; 6], points: &str) {
        use StyleId::*;
        let (code, keys) = match ty {
            NodeType::SvgCircle => (1u8, [Cx, Cy, R, Height, Rx, Ry]),
            NodeType::SvgEllipse => (2, [Cx, Cy, Width, Height, Rx, Ry]),
            NodeType::SvgRect => (3, [X, Y, Width, Height, Rx, Ry]),
            NodeType::SvgLine => (4, [X, Y, Width, Height, Rx, Ry]),
            NodeType::SvgPolyline => (5, [X, Y, Width, Height, Rx, Ry]),
            NodeType::SvgPolygon => (6, [X, Y, Width, Height, Rx, Ry]),
            _ => unreachable!(),
        };
        let mut input = vec![code];
        let mut lengths = BTreeMap::new();
        let mut text = BTreeMap::new();
        for (i, arg) in args.iter().enumerate() {
            input.extend(arg.map(f32::to_bits).unwrap_or(u32::MAX).to_le_bytes());
            if let Some(a) = arg {
                if code == 4 {
                    text.insert(
                        [PropId::X1, PropId::Y1, PropId::X2, PropId::Y2][i],
                        a.to_string(),
                    );
                } else {
                    lengths.insert(keys[i], *a);
                }
            }
        }
        text.insert(PropId::Points, points.to_owned());
        input.extend(points.as_bytes());
        let mut answer = vec![];
        if let Some(g) = (Probe { seed: None }).geometry(1, ty, &text, &lengths) {
            let (kind, data) = geometry(&g);
            answer.push(kind);
            answer.extend(data);
        }
        emit("shape", &input, &words(&answer));
    }
    pub fn exercise() {
        use NodeType::*;
        let line = (Probe { seed: None }).geometry(1, SvgLine, &line_input(), &BTreeMap::new()).unwrap();
        std::fs::write(env!("PORT_LINE_ORIGINAL"), format!("{line:?}")).unwrap();
        for ty in [SvgPolygon, SvgPolyline] {
            for p in [
                "",
                "0",
                "0 0",
                "0 0 3",
                "0,-2.5 3,4",
                "0,0 1,2,3,4 5",
                "-1e3 4 5 6 xx",
            ] {
                sample(ty, [None; 6], p);
            }
        }
        for ty in [SvgCircle, SvgEllipse, SvgRect, SvgLine] {
            for i in 0..32usize {
                let mut a = [Some(-2.5), Some(1.), Some(4.), Some(8.), None, None];
                if i < 4 {
                    a[0] = None;
                    a[2] = [None, Some(0.), Some(-1.), Some(1.)][i];
                }
                if i == 5 {
                    a[3] = None;
                }
                if i == 6 {
                    a[3] = Some(0.);
                }
                if ty == SvgRect || ty == SvgEllipse {
                    let radii = [None, Some(-2.), Some(0.), Some(1.), Some(6.)];
                    a[4] = radii[i % 5];
                    a[5] = radii[(i / 5) % 5];
                }
                sample(ty, a, "");
            }
        }
        for t in [
            "",
            "none",
            "translate(0 0)",
            "translate(2,3) scale(-1,2)",
            "rotate(90 4 5)",
            "scale(4) rotate(-20)",
            "skewX(15)",
            "skewY(0)",
            "matrix(1 0 0 1 1 2)",
            "rotate(NaN)",
            "scale(1e35) scale(1e35)",
            "bad(1)",
        ] {
            let mut a = vec![];
            match svg::TransformList::parse(t) {
                Some(l) if l.is_finite() => {
                    let m = l.matrix();
                    if m == svg::transform::IDENTITY {
                        a.push(1);
                    } else {
                        a.push(2);
                        a.extend(words(&m.map(f32::to_bits)));
                    }
                }
                _ => a.push(0),
            }
            emit("transform", t.as_bytes(), &a);
        }
    }
}

fn test_arcs() {
    for (large, sweep) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        for r in [1., 7., 120.] {
            let d = format!("M{r} 0 A{r} {r} 0 {large} {sweep} 0 {r}");
            let p = svg::parse_d_whole(&d).unwrap();
            let want = segments(&p.0.iter().map(shapes::convert).collect::<Vec<_>>());
            emit("arc", d.as_bytes(), &words(&want));
        }
    }
    measure(&Geometry::Ellipse {
        cx: 0.,
        cy: 0.,
        rx: 1.,
        ry: 1.,
    });
}

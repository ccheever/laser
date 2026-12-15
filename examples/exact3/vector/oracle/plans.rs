include!("lower.rs");
include!("output.rs");
use exact_vector::{lower::lower_plan, record::*};
fn words(v: &[u32]) -> Vec<u8> {
    v.iter().flat_map(|w| w.to_le_bytes()).collect()
}
fn segments(segs: &[Seg]) -> Vec<u32> {
    let mut a = vec![segs.len() as u32];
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
        r.nodes.len() as u32,
        r.rows.len() as u32,
    ];
    if let Some(v) = r.view_box {
        t.extend(v.map(f32::to_bits));
    }
    if let Some(s) = &r.label {
        t.push(s.len() as u32);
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
                s.dashes.len() as u32,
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
fn plan(p: exact_plan::Plan) {
    let (records, rejected) = lower_plan(&p, None);
    let mut a = vec![];
    if !rejected.is_empty() {
        for r in rejected {
            a.extend(r.site.to_le_bytes());
            for s in [r.what, r.fix] {
                a.extend((s.len() as u32).to_le_bytes());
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
        a.extend((t.len() as u32).to_le_bytes());
        a.extend(words(&t));
    }
    emit("bake", &a, &exact_vector::bake(&p).unwrap());
}
fn main() {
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
    for k in 0..6 {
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
                    Geometry::Path(vec![Seg::Close; 65539])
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
            let mut data = vec![(i % 2) as u8, bounds.len() as u8];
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

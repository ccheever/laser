include!(env!("BINDINGS"));
use exact_vector::record::*;
fn main() {
    let mut seed = 0x12345u32;
    let mut count = 0;
    for x in [0., 100., 250., 500., 1000., f32::MAX, f32::INFINITY] {
        let g = Geometry::Path(vec![Seg::Move(0., 0.), Seg::Line(x, 0.)]);
        for i in 0..1024 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let d = match i {
                0 => vec![],
                1 => vec![0.0001; 2],
                2 => vec![0.25; 2],
                3 => vec![4.; 2],
                4 => vec![f32::MAX; 2],
                _ => vec![f32::from_bits(seed); i % 13],
            };
            let code = match check_dash_budget(&g, &d) {
                Ok(()) => 0,
                Err("stroke-dasharray entry must be finite and non-negative") => 1,
                Err("stroke-dasharray period must be finite") => 2,
                Err("stroke-dasharray period is below minimum 0.25 user units") => 3,
                Err("stroke-dasharray exceeds maximum 1,000 computed dashes") => 4,
                Err(e) => panic!("{e}"),
            };
            assert_eq!(ffi::vector_check_dash_budget(x, &d).unwrap(), code);
            count += 1;
        }
    }
    println!("{count} dash checks");
    wire_cases();
}

fn fixture(i: u32) -> Record {
    let geometry = match i % 3 {
        0 => Geometry::Path(vec![
            Seg::Move(0., 0.),
            Seg::Line(100., 0.),
            Seg::Cubic(12., 4., 7., 9., 22., -4.),
            Seg::Close,
        ]),
        1 => Geometry::Rect {
            x: -2.,
            y: 5.,
            w: 70.,
            h: 15.,
            rx: 3.,
            ry: 4.,
        },
        _ => Geometry::Ellipse {
            cx: 12.,
            cy: 1.,
            rx: 40.,
            ry: 23.,
        },
    };
    let shape = Shape {
        geometry,
        fill: Paint::Row(0),
        fill_opacity: 0.5,
        even_odd: true,
        stroke: Paint::Color {
            light: i,
            dark: 777,
        },
        stroke_opacity: 0.8,
        width: 2.,
        cap: Cap::Square,
        join: Join::Bevel,
        miter: 4.,
        dashes: vec![3., 5.],
        dash_offset: -1.,
    };
    Record {
        view_box: Some([0., 0., 100., 100.]),
        align: Align::Fit(1, 1),
        slice: true,
        label: Some("A🙂é".into()),
        nodes: vec![
            Node {
                parent: None,
                transform: None,
                opacity: 1.,
                shape: None,
            },
            Node {
                parent: Some(0),
                transform: Some([1., 0., 0., 1., 20., 50.]),
                opacity: 0.25,
                shape: Some(shape),
            },
        ],
        rows: vec![Row {
            site: i,
            what: Dynamic::Fill,
        }],
    }
}
fn wire_cases() {
    let swift = std::fs::read("apple/vectors/swift/VectorRecord.swift").unwrap();
    assert!(ffi::vector_swift_guards(&swift).unwrap());
    assert!(!ffi::vector_swift_guards(b"invalidParent").unwrap());
    let errors = [
        "",
        "stroke-dasharray entry must be finite and non-negative",
        "stroke-dasharray period must be finite",
        "stroke-dasharray period is below minimum 0.25 user units",
        "stroke-dasharray exceeds maximum 1,000 computed dashes",
        "vector wire exceeds 64 KiB budget",
        "truncated",
        "non-finite float",
        "coordinate out of [-1e5, 1e5] range",
        "unknown alignment",
        "node count exceeds 256 limit",
        "invalid utf8 label",
        "paint row index out of range",
        "unknown paint tag",
        "parent must precede child",
        "parent must be a group",
        "group nesting exceeds depth 8",
        "stroke width exceeds 64 limit",
        "miter limit out of [1, 10]",
        "total segments exceed 2,048 limit",
        "unknown path verb",
        "unknown node kind",
        "trailing bytes",
    ];
    let mut seed = 42u32;
    let mut ok = 0;
    let mut buf = vec![0u32; 131072];
    let mut dst = vec![0u8; 65536];
    for i in 0..20000 {
        let mut bytes = encode(&fixture(i));
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let j = seed as usize % bytes.len();
        match i % 10 {
            0 => bytes.truncate(j),
            1 => bytes.push(7),
            2 => {}
            3 if i < 10 => bytes.resize(65537, 0),
            _ => bytes[j] ^= (seed >> 16) as u8,
        }
        let reference = decode_runtime(&bytes);
        let result = ffi::vector_decode_runtime(&bytes, &mut buf).unwrap();
        let status = ffi::vector_validate_runtime_wire(&bytes).unwrap();
        assert_eq!(status, result as u32);
        assert_eq!(
            errors[status as usize],
            reference.as_ref().err().copied().unwrap_or(""),
            "case {i} offset {j}"
        );
        if let Ok(record) = reference {
            let tape = &buf[..(result >> 32) as usize];
            let n = ffi::vector_try_encode(tape, &mut dst).unwrap();
            assert_eq!(n as u32, 0);
            assert_eq!(&dst[..(n >> 32) as usize], encode(&record), "case {i}");
            ok += 1;
        }
    }
    println!("20000 wire cases, {ok} canonical reencodings, Swift guards");
}

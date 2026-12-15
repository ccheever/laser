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
const ERRORS: &[&str] = &[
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

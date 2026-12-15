// Vectors for the published shared modules. Each declaration is written
// as gds_shape_declare takes it, so the K replay builds the same shape
// from the same parts Rust compared.
use super::extras::{describe, retired_pairs};
use super::*;

fn d_true(w: &mut Writer) {
    w.bool(true);
}
fn d_seven(w: &mut Writer) {
    w.u16(7);
}
fn d_eight(w: &mut Writer) {
    w.u16(8);
}
fn d_text(w: &mut Writer) {
    w.str("ab");
}

fn types(s: &Shape, w: &mut Writer) {
    match s {
        Shape::Seq(x, _) | Shape::Array(x, _) | Shape::Option(x) => {
            w.str("");
            types(x, w)
        }
        Shape::Record(r) => {
            w.str(r.name);
            for f in &r.fields {
                types(&f.shape, w)
            }
        }
        Shape::Enum(e) => {
            w.str(e.name);
            for v in &e.variants {
                w.str("");
                for f in &v.fields {
                    types(&f.shape, w)
                }
            }
        }
        _ => w.str(""),
    }
}

fn marks(s: &Shape, out: &mut Vec<u32>) {
    match s {
        Shape::Str(c) => out.push(c.0),
        Shape::Seq(x, c) => {
            out.push(c.0);
            marks(x, out)
        }
        Shape::Array(x, _) | Shape::Option(x) => {
            out.push(u32::MAX);
            marks(x, out)
        }
        Shape::Record(r) => {
            out.push(u32::MAX);
            for f in &r.fields {
                marks(&f.shape, out)
            }
        }
        Shape::Enum(e) => {
            out.push(u32::MAX);
            for v in &e.variants {
                out.push(v.planned.0 as u32);
                for f in &v.fields {
                    marks(&f.shape, out)
                }
            }
        }
        _ => out.push(u32::MAX),
    }
}

/// wire, names, types, defaults, retired (node index, tag) and marks.
pub fn declaration(s: &Shape, w: &mut Writer) {
    w.bytes(&shape_bytes(s));
    w.section(|w| describe(s, w, ""));
    w.section(|w| types(s, w));
    w.section(|w| defaults(w, s, None));
    let mut pairs = Vec::new();
    retired_pairs(s, &mut pairs, &mut 0);
    w.u32(pairs.len() as u32);
    for (node, tag) in pairs {
        w.u32((node / 8) as u32);
        w.u32(tag);
    }
    let mut m = Vec::new();
    marks(s, &mut m);
    w.u32(m.len() as u32);
    for x in m {
        w.u32(x);
    }
}

fn field(tag: u32, name: &'static str, shape: Shape) -> Field {
    Field {
        tag,
        name,
        shape,
        default: None,
    }
}

fn record(id: u64, name: &'static str, fields: Vec<Field>) -> Shape {
    Shape::Record(Record {
        id,
        name,
        fields,
        retired: Retired::default(),
    })
}

fn variant(tag: u32, name: &'static str, fields: Vec<Field>) -> Variant {
    Variant {
        tag,
        name,
        fields,
        retired: Retired::default(),
        planned: Planned(true),
    }
}

/// Shapes that differ from the base in one part each. Rust equality
/// decides each ordered pair.
fn family() -> Vec<Shape> {
    let state = Shape::Enum(exact_game_data::Enum {
        id: 41,
        name: "State",
        variants: vec![
            variant(0, "Idle", vec![]),
            variant(3, "Moving", vec![field(1, "speed", Shape::U16), field(2, "dir", Shape::I8)]),
        ],
    });
    let inner = record(77, "Spot", vec![field(5, "x", Shape::F32), field(6, "y", Shape::F64)]);
    let base = record(
        12,
        "Unit",
        vec![
            field(1, "alive", Shape::Bool),
            field(2, "hp", Shape::U16),
            field(4, "name", Shape::Str(Cap(16))),
            field(5, "path", Shape::Seq(Box::new(inner.clone()), Cap(8))),
            field(7, "grid", Shape::Array(Box::new(Shape::I32), 3)),
            field(8, "spot", Shape::Option(Box::new(inner))),
            field(9, "state", state),
            field(10, "count", Shape::U64),
        ],
    );
    let edit = |f: &dyn Fn(&mut Record)| {
        let mut s = base.clone();
        if let Shape::Record(r) = &mut s {
            f(r)
        }
        s
    };
    let in_enum = |f: &dyn Fn(&mut Enum)| {
        edit(&|r| {
            if let Shape::Enum(e) = &mut r.fields[6].shape {
                f(e)
            }
        })
    };
    let in_spot = |f: &dyn Fn(&mut Record)| {
        edit(&|r| {
            if let Shape::Option(x) = &mut r.fields[5].shape {
                if let Shape::Record(s) = &mut **x {
                    f(s)
                }
            }
        })
    };
    vec![
        base.clone(),
        // Outside equality: capacities, defaults, retired tags, planned.
        edit(&|r| r.fields[2].shape = Shape::Str(Cap::NONE)),
        edit(&|r| r.fields[3].shape = Shape::Seq(Box::new(record(77, "Spot", vec![field(5, "x", Shape::F32), field(6, "y", Shape::F64)])), Cap(2))),
        edit(&|r| r.fields[1].default = Some(d_seven)),
        edit(&|r| {
            r.fields[1].default = Some(d_eight);
            r.fields[0].default = Some(d_true);
            r.fields[2].default = Some(d_text);
        }),
        edit(&|r| r.retired = Retired(vec![3, 6])),
        in_enum(&|e| e.variants[1].planned = Planned(false)),
        in_enum(&|e| e.variants[0].retired = Retired(vec![9])),
        // Inside equality.
        edit(&|r| r.name = "Unit2"),
        edit(&|r| r.id = 13),
        edit(&|r| r.fields[1].name = "health"),
        edit(&|r| r.fields[1].tag = 3),
        edit(&|r| r.fields[1].shape = Shape::U32),
        edit(&|r| r.fields[4].shape = Shape::Array(Box::new(Shape::I32), 4)),
        edit(&|r| r.fields.swap(0, 1)),
        edit(&|r| {
            r.fields.pop();
        }),
        in_enum(&|e| e.name = "Mode"),
        in_enum(&|e| e.id = 42),
        in_enum(&|e| e.variants[1].name = "Walking"),
        in_enum(&|e| e.variants[1].tag = 4),
        in_enum(&|e| e.variants[1].fields[0].name = "pace"),
        in_spot(&|s| s.name = "Place"),
        in_spot(&|s| s.fields[0].name = "u"),
        // A decoded shape: no names anywhere.
        Shape::decode(&mut Reader::new(&shape_bytes(&base))).unwrap(),
    ]
}

pub fn equality() {
    let all = family();
    for a in &all {
        for b in &all {
            let mut w = Writer::new();
            w.section(|w| declaration(a, w));
            w.section(|w| declaration(b, w));
            w.bool(a == b);
            w.u64(a.least());
            emit("gdsequal", w);
        }
    }
}

mod typed {
    use exact_game_data::{Seq, Str};

    #[derive(Clone, Copy, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.inner")]
    pub struct Inner {
        pub x: f32,
        pub y: f64,
    }

    #[derive(Clone, Copy, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.state")]
    pub enum State {
        Idle,
        Moving(u16, i8),
        Held(Inner),
    }

    #[derive(Clone, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.unit")]
    pub struct Unit {
        pub alive: bool,
        pub hp: u16,
        #[data(owned)]
        pub name: String,
        pub code: Str<4>,
        #[data(owned)]
        pub path: Vec<Inner>,
        pub ring: Seq<u16, 3>,
        pub grid: [i8; 2],
        pub spot: Option<Inner>,
        pub state: State,
        #[data(owned)]
        pub bytes: Vec<u8>,
        pub big: i64,
    }

    #[derive(Clone, Copy, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.empty")]
    pub struct Empty {}

    #[derive(Clone, Copy, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.hollow")]
    pub struct Hollow {
        pub items: [Empty; 0],
        pub after: u8,
    }

    pub fn units() -> Vec<Unit> {
        let mut ring = Seq::new();
        ring.push(7).unwrap();
        ring.push(9).unwrap();
        let inner = Inner { x: 1.5, y: -2.25 };
        vec![
            Unit {
                alive: true,
                hp: 300,
                name: "héllo".into(),
                code: Str::new("abcd").unwrap(),
                path: vec![inner, Inner { x: 0.0, y: 3.0 }],
                ring,
                grid: [-1, 2],
                spot: Some(inner),
                state: State::Moving(5, -3),
                bytes: vec![1, 2, 3],
                big: -40,
            },
            Unit {
                alive: false,
                hp: 0,
                name: String::new(),
                code: Str::new("").unwrap(),
                path: vec![],
                ring: Seq::new(),
                grid: [0, 0],
                spot: None,
                state: State::Held(inner),
                bytes: vec![],
                big: i64::MIN,
            },
            Unit {
                alive: true,
                hp: 1,
                name: "x".into(),
                code: Str::new("ab").unwrap(),
                path: vec![],
                ring: Seq::new(),
                grid: [3, 4],
                spot: None,
                state: State::Idle,
                bytes: vec![0],
                big: 1,
            },
        ]
    }
}

fn value_case<T: Data>(input: &[u8]) {
    let mut r = Reader::new(input);
    let v = T::decode(&mut r);
    let mut w = Writer::new();
    w.section(|w| declaration(&T::shape(), w));
    w.bytes(input);
    outcome(&mut w, v.as_ref().err().cloned(), r.position());
    if let Ok(value) = v {
        let mut again = Writer::new();
        value.encode(&mut again);
        w.bytes(again.as_bytes());
    }
    emit("gdsvalue", w);
}

/// Each sample whole, cut at every length, and with each byte flipped
/// by 0x01 and 0xff, decoded as Rust's derive decodes it.
fn value_inputs<T: Data>(value: &T) {
    let mut w = Writer::new();
    value.encode(&mut w);
    let bytes = w.into_bytes();
    value_case::<T>(&bytes);
    for cut in 0..bytes.len() {
        value_case::<T>(&bytes[..cut]);
    }
    for at in 0..bytes.len() {
        for mask in [0x01u8, 0xff] {
            let mut b = bytes.clone();
            b[at] ^= mask;
            value_case::<T>(&b);
        }
    }
}

pub fn values() {
    for unit in typed::units() {
        value_inputs(&unit);
    }
    value_inputs(&typed::Hollow { items: [], after: 9 });
}

fn spec(w: &mut Writer, code: &str, text: &str, args: &[refusal::Argument]) {
    use refusal::Argument::*;
    w.str(code);
    w.str(text);
    w.u32(args.len() as u32);
    for a in args {
        match a {
            Unsigned(n) => {
                w.u8(1);
                w.u64(*n)
            }
            Float(b) => {
                w.u8(2);
                w.u32(*b)
            }
            Text(t) => {
                w.u8(3);
                w.str(t)
            }
            Owned(t) => {
                w.u8(3);
                w.str(t)
            }
            Signed(n) => {
                w.u8(4);
                w.u64(*n as u64)
            }
            Formats(f) => {
                w.u8(6);
                w.bytes(f)
            }
            Float64(b) => {
                w.u8(7);
                w.u64(*b)
            }
            Nested(inner) => {
                w.u8(5);
                w.section(|w| spec(w, inner.code, "", &inner.arguments))
            }
        }
    }
}

/// Fragments as core builds them; Rust writes each receipt.
pub fn fragments() {
    use refusal::{Argument::*, Fragment, Refusal};
    let inner = Refusal {
        code: "E0012",
        arguments: vec![Unsigned(65536), Text("map")],
    };
    let bare = Refusal {
        code: "E0003",
        arguments: vec![],
    };
    let cases: Vec<(&'static str, String, Vec<refusal::Argument>)> = vec![
        ("E0498", "the content resource `stock` is initialised".into(), vec![Text("stock")]),
        ("E0499", "content digest 0x0000000000000007 already names other bytes".into(), vec![Unsigned(7)]),
        ("E0494", "two digests".into(), vec![Unsigned(1), Text("é"), Unsigned(u64::MAX), Unsigned(0)]),
        ("E0010", String::new(), vec![Float(0x7fc0_0001), Float(0x8000_0000)]),
        ("E0011", "wide".into(), vec![Float64(0x7ff8_0000_0000_0001), Float64(1)]),
        ("E0121", "offset 0 does not hold at most 256 MiB".into(), vec![Unsigned(0), Owned("at most 256 MiB".into())]),
        ("E0201", "signed".into(), vec![Signed(-1), Signed(i64::MIN), Signed(i64::MAX)]),
        ("E0202", "formats".into(), vec![Formats(vec![0, 1, 255]), Formats(vec![])]),
        ("E0203", "nested".into(), vec![Nested(Box::new(inner.clone())), Unsigned(3), Nested(Box::new(bare))]),
        ("E0003", String::new(), vec![]),
    ];
    for (code, text, args) in cases {
        let f = Fragment::new(text.clone(), code, args.clone());
        let mut receipt = Vec::new();
        f.data
            .write(|b| {
                receipt.extend_from_slice(b);
                Ok::<(), ()>(())
            })
            .unwrap();
        let mut w = Writer::new();
        w.section(|w| spec(w, code, &text, &args));
        w.str(&f.to_string());
        w.bytes(&receipt);
        emit("gdsfragment", w);
    }
}

/// Every DecodeError reason the crate names, with Rust's Display.
pub fn decode_errors() {
    use DecodeError::*;
    let whats = [
        "a bool",
        "a length within the bytes",
        "a count within the bytes",
        "UTF-8",
        "the end of the value",
        "a shape",
        "a shape nested at most 64 deep",
        "unique field tags; give each field its own tag",
        "a byte read at most a thousand times",
        "a count the bytes that remain can hold",
        "a hole at a place the value has",
        "a growing list whose items encode to at least one byte",
    ];
    let mut all = vec![
        End { at: 0 },
        End { at: u32::MAX as usize },
        UnknownField { ty: 0, tag: 0 },
        MissingField { ty: u64::MAX, tag: u32::MAX },
        UnknownVariant { ty: 0x0123_4567_89ab_cdef, tag: 7 },
        TooLong { capacity: 0, len: 1 },
        TooLong { capacity: 255, len: u32::MAX as usize },
        Reshaped { ty: 1 },
    ];
    for (i, what) in whats.iter().enumerate() {
        all.push(Invalid { at: i * 1000, what });
    }
    for e in all {
        let mut w = Writer::new();
        outcome(&mut w, Some(e.clone()), 0);
        w.str(&e.to_string());
        emit("gdsdecode", w);
    }
}

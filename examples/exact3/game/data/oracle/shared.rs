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

    // Saved and current declarations for typed evolution (gdsevolve).
    #[derive(Clone, Copy, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.pair")]
    pub struct Pair {
        #[data(tag = 1)]
        pub a: u8,
        #[data(tag = 2)]
        pub b: u8,
    }

    #[derive(Clone, Copy, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.pair", retired = [1])]
    pub struct Kept {
        #[data(tag = 2)]
        pub b: u8,
    }

    #[derive(Clone, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.pairs")]
    pub struct Pairs {
        #[data(tag = 1, owned)]
        pub items: Vec<Pair>,
        #[data(tag = 2)]
        pub after: u8,
    }

    #[derive(Clone, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.pairs")]
    pub struct KeptList {
        #[data(tag = 1, owned)]
        pub items: Vec<Kept>,
        #[data(tag = 2)]
        pub after: u8,
    }

    // The slot replays count kind-1 (U8) reads as nested.rs's counted
    // Byte, so these slot cases use U16 leaves.
    #[derive(Clone, Copy, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.duo")]
    pub struct Duo {
        #[data(tag = 1)]
        pub a: u16,
        #[data(tag = 2)]
        pub b: u16,
    }

    #[derive(Clone, Copy, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.duo", retired = [1])]
    pub struct DuoKept {
        #[data(tag = 2)]
        pub b: u16,
    }

    #[derive(Clone, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.duos")]
    pub struct Duos {
        #[data(tag = 1, owned)]
        pub items: Vec<Duo>,
        #[data(tag = 2)]
        pub after: u16,
    }

    #[derive(Clone, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.duos")]
    pub struct DuosKept {
        #[data(tag = 1, owned)]
        pub items: Vec<DuoKept>,
        #[data(tag = 2)]
        pub after: u16,
    }

    #[derive(Clone, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.text")]
    pub struct Wide {
        #[data(tag = 1, owned)]
        pub s: String,
        #[data(tag = 2)]
        pub on: bool,
    }

    #[derive(Clone, Copy, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.text")]
    pub struct Narrow {
        #[data(tag = 1)]
        pub s: Str<1>,
        #[data(tag = 2)]
        pub on: bool,
    }

    #[derive(Clone, Copy, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.real")]
    pub struct Real {
        #[data(tag = 1)]
        pub x: f32,
        #[data(tag = 2)]
        pub y: f64,
    }

    #[derive(Clone, Copy, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.real")]
    pub struct RealSwapped {
        #[data(tag = 2)]
        pub y: f64,
        #[data(tag = 1)]
        pub x: f32,
    }

    #[derive(Clone, Copy, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.grown")]
    pub struct Bare {
        #[data(tag = 1)]
        pub a: u8,
    }

    #[derive(Clone, Copy, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.grown")]
    pub struct Grown {
        #[data(tag = 1)]
        pub a: u8,
        #[data(tag = 10, default)]
        pub s: Str<4>,
        #[data(tag = 11, default)]
        pub x: f32,
    }

    // A shader parameter record as render-core packs one.
    #[derive(Clone, Copy, Debug, PartialEq, exact_game_core::Data)]
    #[data(name = "gds.tint")]
    pub struct Tint {
        pub color: [f32; 4],
        pub strength: f32,
        pub mode: u32,
        pub offset: [i16; 2],
        pub on: bool,
        pub inner: Inner,
        pub layers: [[u8; 3]; 2],
        pub big: u64,
        pub small: i8,
    }

    pub fn tints() -> Vec<Tint> {
        let inner = Inner { x: 0.5, y: 2.0 };
        vec![
            Tint { color: [1.0, 0.5, 0.25, 1.0], strength: 0.75, mode: 3, offset: [-2, 9], on: true, inner, layers: [[1, 2, 3], [4, 5, 6]], big: u64::MAX, small: -1 },
            Tint { color: [0.0; 4], strength: 0.0, mode: 0, offset: [0, 0], on: false, inner, layers: [[0; 3]; 2], big: 0, small: 0 },
        ]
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

// Shared sorts through one warmed scratch, as a renderer reuses it. Mode
// 0 sorts by key; mode 1 by a comparison (descending key). Each row
// holds mode, fault, n, the keys, then the original indices in Rust's
// sorted order.
pub fn sorts() {
    let mut scratch = SortScratch::new();
    let mut seed = 0x2468ace1u32;
    for n in [0u32, 1, 2, 3, 4, 5, 8, 13, 16, 17, 31, 32, 33, 64, 100, 255, 256, 257] {
        for spread in [2u64, 5, u64::MAX] {
            let keys: Vec<u64> = (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    let x = ((seed as u64) << 32) | seed.rotate_left(13) as u64;
                    if spread == u64::MAX { x } else { x % spread }
                })
                .collect();
            for mode in [0u8, 1] {
                for fault in [SortFault::None, SortFault::ReverseEqual] {
                    let mut items: Vec<(u64, u32)> = keys.iter().copied().zip(0..).collect();
                    scratch.set_fault(fault);
                    if mode == 0 {
                        shared_sort_by_key_with(&mut items, &mut scratch, |p| p.0);
                    } else {
                        shared_sort_by_with(&mut items, &mut scratch, |a, b| b.0.cmp(&a.0));
                    }
                    let mut w = Writer::new();
                    w.u8(mode);
                    w.u8((fault == SortFault::ReverseEqual) as u8);
                    w.u32(n);
                    for &k in &keys {
                        w.u64(k);
                    }
                    for &(_, i) in &items {
                        w.u32(i);
                    }
                    emit("gdssort", w)
                }
            }
        }
    }
    scratch.set_fault(SortFault::None);
}

fn size<T: Data>(v: &T) -> u32 {
    let mut w = Writer::new();
    v.encode(&mut w);
    w.as_bytes().len() as u32
}

fn whole<T: Data>(v: &T) -> u32 {
    size(v)
}

fn record_fields(s: &Shape) -> Vec<(u32, u8, &'static str)> {
    let Shape::Record(r) = s else { panic!("not a record") };
    r.fields.iter().map(|f| (f.tag, shape_bytes(&f.shape)[0], f.name)).collect()
}

// One layout row: the declaration, each field's tag, wire kind and name,
// then each sample's encoded size of every field.
fn layout_row(s: &Shape, samples: &[Vec<u32>]) {
    let fields = record_fields(s);
    let mut w = Writer::new();
    w.u8(0);
    w.section(|w| declaration(s, w));
    w.u32(fields.len() as u32);
    for &(tag, kind, name) in &fields {
        w.u32(tag);
        w.u8(kind);
        w.str(name);
    }
    w.u32(samples.len() as u32);
    for sizes in samples {
        assert_eq!(sizes.len(), fields.len());
        for &x in sizes {
            w.u32(x);
        }
    }
    emit("gdsfields", w)
}

// The snippet check: Rust accepts a declared list exactly when it equals
// the record's names in order. code, index and field are the K detail.
fn match_row(s: &Shape, declared: &[&str]) {
    let names: Vec<&str> = record_fields(s).iter().map(|f| f.2).collect();
    let mut expect = (0u32, declared.len() as u32, 0u32);
    for (i, d) in declared.iter().enumerate() {
        if names.get(i) == Some(d) {
            continue;
        }
        expect = match names.iter().position(|n| n == d) {
            None => (3, i as u32, 0),
            Some(j) => (4, i as u32, j as u32),
        };
        break;
    }
    if expect.0 == 0 && declared.len() < names.len() {
        expect = (5, declared.len() as u32, declared.len() as u32);
    }
    let mut w = Writer::new();
    w.u8(1);
    w.section(|w| declaration(s, w));
    w.section(|w| {
        for d in declared {
            w.str(d)
        }
    });
    w.u8((declared == names.as_slice()) as u8);
    assert_eq!(declared == names.as_slice(), expect.0 == 0);
    w.u32(expect.0);
    w.u32(expect.1);
    w.u32(expect.2);
    emit("gdsfields", w)
}

fn lists(s: &Shape) {
    let names: Vec<&str> = record_fields(s).iter().map(|f| f.2).collect();
    let n = names.len();
    match_row(s, &names);
    match_row(s, &[]);
    match_row(s, &names[..n - 1]);
    let mut swapped = names.clone();
    swapped.swap(0, 1);
    match_row(s, &swapped);
    let mut late = names.clone();
    late.swap(n - 2, n - 1);
    match_row(s, &late);
    let mut extra = names.clone();
    extra.push(names[0]);
    match_row(s, &extra);
    let mut unknown = names.clone();
    unknown[n / 2] = "zz";
    match_row(s, &unknown);
    let mut case = names.clone();
    let upper = names[1].to_uppercase();
    case[1] = &upper;
    match_row(s, &case);
}

pub fn fields() {
    let tints = typed::tints();
    let samples: Vec<Vec<u32>> = tints
        .iter()
        .map(|t| {
            let v = vec![size(&t.color), size(&t.strength), size(&t.mode), size(&t.offset), size(&t.on), size(&t.inner), size(&t.layers), size(&t.big), size(&t.small)];
            assert_eq!(v.iter().sum::<u32>(), whole(t));
            v
        })
        .collect();
    layout_row(&typed::Tint::shape(), &samples);
    let units = typed::units();
    let samples: Vec<Vec<u32>> = units
        .iter()
        .map(|u| {
            let v = vec![size(&u.alive), size(&u.hp), size(&u.name), size(&u.code), size(&u.path), size(&u.ring), size(&u.grid), size(&u.spot), size(&u.state), size(&u.bytes), size(&u.big)];
            assert_eq!(v.iter().sum::<u32>(), whole(u));
            v
        })
        .collect();
    layout_row(&typed::Unit::shape(), &samples);
    let inner = typed::Inner { x: 1.5, y: -2.0 };
    assert_eq!(size(&inner.x) + size(&inner.y), whole(&inner));
    layout_row(&typed::Inner::shape(), &[vec![size(&inner.x), size(&inner.y)]]);
    lists(&typed::Tint::shape());
    lists(&typed::Unit::shape());
    lists(&typed::Inner::shape());
    // E07: two fields with one name; the lists compare by position.
    let twin = record(3, "Twin", vec![field(1, "a", Shape::U8), field(2, "a", Shape::Bool)]);
    for list in [&["a", "a"][..], &["a"], &["a", "a", "a"], &["a", "b"]] {
        match_row(&twin, list);
    }
    // E08: a zero-length array of Str encodes nothing.
    // The derive takes no String field, so the record is declared by hand.
    let names: [String; 0] = [];
    let notext = record(99, "NoText", vec![field(1, "names", <[String; 0]>::shape()), field(2, "after", u8::shape())]);
    layout_row(&notext, &[vec![size(&names), size(&7u8)]]);
}

// One typed evolution: the saved and current declarations, the input,
// and what Rust's evolving reader gives for the current type.
fn evolve_row(old: &Shape, now: &Shape, input: &[u8], result: Result<Vec<u8>, DecodeError>, pos: usize) {
    let mut w = Writer::new();
    w.section(|w| declaration(old, w));
    w.section(|w| declaration(now, w));
    w.bytes(input);
    outcome(&mut w, result.as_ref().err().cloned(), pos);
    w.bytes(&result.unwrap_or_default());
    emit("gdsevolve", w)
}

fn evolve_case<O: Data, N: Data>(input: &[u8]) {
    let (a, b) = (O::shape(), N::shape());
    let mut wire = Wire::default();
    a.evolved(&b, 0, &mut wire).unwrap();
    let mut r = Reader::evolving(input, &wire);
    let decoded = N::decode(&mut r);
    evolve_row(&a, &b, input, decoded.map(|v| encode(&v)), r.position());
}

/// Each input whole, cut at every length, and with each byte flipped by
/// 0x01 and 0xff.
fn evolve_inputs<O: Data, N: Data>(bytes: &[u8]) {
    evolve_case::<O, N>(bytes);
    for cut in 0..bytes.len() {
        evolve_case::<O, N>(&bytes[..cut]);
    }
    for at in 0..bytes.len() {
        for mask in [0x01u8, 0xff] {
            let mut b = bytes.to_vec();
            b[at] ^= mask;
            evolve_case::<O, N>(&b);
        }
    }
}

fn d_xy(w: &mut Writer) {
    w.str("xy");
}
fn d_x(w: &mut Writer) {
    w.str("x");
}
fn d_nan(w: &mut Writer) {
    w.raw(&[0x45, 0x23, 0x81, 0xff]);
}
fn d_long(w: &mut Writer) {
    w.str("x");
    w.u8(0);
}

/// E01 through the crate and shared slot replays: a retired saved field
/// is stepped over at the top and inside a list.
pub fn slot_cases() {
    use typed::*;
    for fault in [CodecFault::None, CodecFault::DecodeToSkip] {
        super::slot::<Duo, DuoKept>(&Duo { a: 33, b: 99 }, fault, false);
        let items = vec![Duo { a: 1, b: 2 }, Duo { a: 3, b: 4 }];
        super::slot::<Duos, DuosKept>(&Duos { items, after: 5 }, fault, false);
    }
}

pub fn evolves() {
    use typed::*;
    let bytes = |v: &dyn Fn(&mut Writer)| {
        let mut w = Writer::new();
        v(&mut w);
        w.into_bytes()
    };
    // E01: a retired saved field is stepped over, also inside a list.
    evolve_inputs::<Pair, Kept>(&[33, 99]);
    let pairs = Pairs { items: vec![Pair { a: 1, b: 2 }, Pair { a: 3, b: 4 }], after: 5 };
    evolve_inputs::<Pairs, KeptList>(&encode(&pairs));
    // E02: a Str over its capacity is TooLong.
    for s in ["", "x", "xy", "\u{e9}"] {
        evolve_inputs::<Wide, Narrow>(&encode(&Wide { s: s.into(), on: true }));
    }
    // E03: floats are written as Writer writes them.
    for (x, y) in [(0x7fc0_0000u32, 0x7ff8_0000_0000_0000u64), (0xff81_2345, 0xfff0_0000_0000_0001), (0x3f80_0000, 0x8000_0000_0000_0000)] {
        let input = bytes(&|w| {
            w.raw(&x.to_le_bytes());
            w.raw(&y.to_le_bytes());
        });
        evolve_case::<Real, Real>(&input);
        evolve_case::<Real, RealSwapped>(&input);
    }
    // Missing fields take their defaults, decoded as their types.
    evolve_inputs::<Bare, Grown>(&[7]);
    // E11: a default the field's type refuses, and other hand-made
    // defaults, decoded as Cursor::or_default does (crate::decode).
    let old = record(31, "Kept", vec![]);
    let with = |d: fn(&mut Writer), s: Shape| {
        let mut f = field(10, "s", s);
        f.default = Some(d);
        record(31, "Kept", vec![f])
    };
    let mut wire = Wire::default();
    let str1 = with(d_xy, Shape::Str(Cap(1)));
    old.evolved(&str1, 0, &mut wire).unwrap();
    let s1 = |b: &[u8]| exact_game_data::decode::<Str<1>>(b).map(|v| encode(&v));
    evolve_row(&old, &str1, &[], s1(&bytes(&|w| d_xy(w))), 0);
    evolve_row(&old, &with(d_x, Shape::Str(Cap(1))), &[], s1(&bytes(&|w| d_x(w))), 0);
    // A default with a byte after its value: Rust refuses it when read
    // (Invalid 5). K's declaration refuses it earlier (shapes_test, why 4),
    // so it has no evolve row.
    assert!(s1(&bytes(&|w| d_long(w))).is_err());
    let real = |b: &[u8]| exact_game_data::decode::<f32>(b).map(|v| encode(&v));
    evolve_row(&old, &with(d_nan, Shape::F32), &[], real(&bytes(&|w| d_nan(w))), 0);
}

/// A wire alone as a build declares it: Shape::decode, then nothing may
/// follow (Invalid 5 at the shape's end). gds_shape_declare's reading.
pub fn declare_case(bytes: &[u8]) {
    let mut r = Reader::new(bytes);
    let v = match Shape::decode(&mut r) {
        Ok(_) if r.position() != bytes.len() => Err(DecodeError::Invalid { at: r.position(), what: "the end of the value" }),
        v => v,
    };
    let mut w = Writer::new();
    w.bytes(bytes);
    outcome(&mut w, v.as_ref().err().cloned(), r.position());
    if let Ok(shape) = v {
        w.bytes(&shape_bytes(&shape));
    }
    emit("gdsdeclare", w)
}

pub fn declares() {
    let unit = shape_bytes(&typed::Unit::shape());
    declare_case(&unit);
    for cut in [0, 1, unit.len() / 2, unit.len() - 1] {
        declare_case(&unit[..cut]);
    }
    let mut more = unit.clone();
    more.push(0);
    declare_case(&more);
    declare_case(&[1]);
    declare_case(&[1, 1]);
    declare_case(&[17]);
}

/// R11: generated inputs for the value reader and typed evolution.
#[cfg(gds_fuzz)]
pub fn fuzz_values(n: usize, rng: &mut crate::fuzz::Rng) {
    use typed::*;
    let mut seeds: Vec<(fn(&[u8]), Vec<u8>)> = Vec::new();
    for u in units() {
        seeds.push((value_case::<Unit>, encode(&u)));
    }
    for t in tints() {
        seeds.push((value_case::<Tint>, encode(&t)));
    }
    seeds.push((value_case::<Hollow>, encode(&Hollow { items: [], after: 9 })));
    seeds.push((value_case::<Pairs>, encode(&Pairs { items: vec![Pair { a: 1, b: 2 }], after: 3 })));
    seeds.push((value_case::<Wide>, encode(&Wide { s: "é!".into(), on: true })));
    seeds.push((value_case::<Narrow>, encode(&Wide { s: "x".into(), on: false })));
    seeds.push((value_case::<Real>, encode(&Real { x: 1.5, y: -0.0 })));
    seeds.push((value_case::<Grown>, encode(&Bare { a: 4 })));
    for _ in 0..n {
        let (case, seed) = &seeds[rng.below(seeds.len())];
        case(&rng.mutate(seed));
    }
}

#[cfg(gds_fuzz)]
pub fn fuzz_evolve(n: usize, rng: &mut crate::fuzz::Rng) {
    use typed::*;
    let pairs = vec![Pair { a: 1, b: 2 }, Pair { a: 3, b: 4 }];
    let duos = vec![Duo { a: 1, b: 2 }];
    let seeds: Vec<(fn(&[u8]), Vec<u8>)> = vec![
        (evolve_case::<Pair, Kept>, encode(&Pair { a: 33, b: 99 })),
        (evolve_case::<Pairs, KeptList>, encode(&Pairs { items: pairs, after: 5 })),
        (evolve_case::<Wide, Narrow>, encode(&Wide { s: "x".into(), on: true })),
        (evolve_case::<Wide, Narrow>, encode(&Wide { s: "xy".into(), on: false })),
        (evolve_case::<Real, Real>, encode(&Real { x: f32::NAN, y: 2.0 })),
        (evolve_case::<Real, RealSwapped>, encode(&Real { x: 1.0, y: f64::NAN })),
        (evolve_case::<Bare, Grown>, encode(&Bare { a: 7 })),
        (evolve_case::<Duo, DuoKept>, encode(&Duo { a: 1, b: 2 })),
        (evolve_case::<Duos, DuosKept>, encode(&Duos { items: duos, after: 9 })),
    ];
    for _ in 0..n {
        let (case, seed) = &seeds[rng.below(seeds.len())];
        case(&rng.mutate(seed));
    }
}

/// Shared<T> scripts: new, clone, drop and deref on Rust handles whose
/// payload logs its own drop. Each op records (a, b): new (value, 1),
/// clone (value, references), drop (1 when the payload dropped, references
/// left), read (value, references). References count the held handles of
/// the same Shared::new; the drop log is Rust's.
struct Logged(u64, std::rc::Rc<RefCell<Vec<u64>>>);
impl Drop for Logged {
    fn drop(&mut self) {
        self.1.borrow_mut().push(self.0);
    }
}
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 ^ (self.0 >> 29)
    }
    fn below(&mut self, n: usize) -> usize {
        ((self.0 >> 33) as usize ^ self.next() as usize) % n
    }
}
pub fn handles() {
    let mut rng = Lcg(0x5eed_4a11);
    for _ in 0..240 {
        let log = std::rc::Rc::new(RefCell::new(Vec::new()));
        let mut hand: Vec<(Shared<Logged>, u32)> = Vec::new();
        let mut group = 0u32;
        let mut w = Writer::new();
        let ops = 40;
        w.u32(ops);
        for _ in 0..ops {
            let kind = if hand.is_empty() { 0 } else if hand.len() >= 48 { 2 } else { rng.below(4) as u8 };
            let arg = match kind {
                0 => rng.next() >> rng.below(64),
                _ => rng.below(hand.len()) as u64,
            };
            let count = |hand: &Vec<(Shared<Logged>, u32)>, g: u32| hand.iter().filter(|h| h.1 == g).count() as u64;
            let (a, b) = match kind {
                0 => {
                    group += 1;
                    hand.push((Shared::new(Logged(arg, log.clone())), group));
                    (arg, 1)
                }
                1 => {
                    let (h, g) = (hand[arg as usize].0.clone(), hand[arg as usize].1);
                    let v = h.0;
                    hand.push((h, g));
                    (v, count(&hand, g))
                }
                2 => {
                    let before = log.borrow().len();
                    let (h, g) = hand.swap_remove(arg as usize);
                    drop(h);
                    let dropped = log.borrow().len() > before;
                    (dropped as u64, count(&hand, g))
                }
                _ => {
                    let (h, g) = (&hand[arg as usize].0, hand[arg as usize].1);
                    (h.0, count(&hand, g))
                }
            };
            w.u8(kind);
            w.u64(arg);
            w.u64(a);
            w.u64(b);
        }
        emit("gdshandles", w);
    }
}

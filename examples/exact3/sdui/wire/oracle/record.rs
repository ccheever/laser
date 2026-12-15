// A scratch copy of the stock test file imports these recording delegates.
// Each call runs the unmodified crate before emitting the observation.
use exact_engine_wire::{CumulativeBudget, DecodeBudget};
use exact_sdui_wire as r;
use r::*;
#[path = "adapter/tape.rs"]
mod tape;
use std::io::Write;
use tape::Tape;

fn record(op: u8, arg: u64, src: &[u8], words: &[u64], err: u32, bytes: &[u8], answers: &[u64]) {
    let mut f = std::io::stdout().lock();
    for x in [
        op as u64,
        arg,
        src.len() as u64,
        words.len() as u64,
        err.into(),
        bytes.len() as u64,
        answers.len() as u64,
    ] {
        f.write_all(&x.to_le_bytes()).unwrap()
    }
    f.write_all(src).unwrap();
    for x in words {
        f.write_all(&x.to_le_bytes()).unwrap()
    }
    f.write_all(bytes).unwrap();
    for x in answers {
        f.write_all(&x.to_le_bytes()).unwrap()
    }
}
fn status<T>(r: &Result<T, WireError>) -> u32 {
    r.as_ref().err().map_or(0, |x| *x as u32 + 1)
}
fn encode(p: Profile, f: &Frame, checked: bool) -> Result<Vec<u8>, WireError> {
    let ans = if checked {
        r::try_encode_frame(p, f)
    } else {
        Ok(r::encode_frame(p, f))
    };
    let mut t = Tape::default();
    t.frame(f);
    record(
        1,
        p as u64 + 2 * checked as u64,
        &t.data,
        &t.words,
        status(&ans),
        ans.as_deref().unwrap_or(&[]),
        &[],
    );
    ans
}
fn decode(
    b: &[u8],
    q: &mut CumulativeBudget,
    sandbox: bool,
    zero: bool,
) -> Result<Frame, WireError> {
    let ans = if sandbox {
        r::decode_x3wd(b, q)
    } else {
        r::decode_x3rs(b, q)
    };
    let p = if sandbox {
        Profile::Sandboxed
    } else {
        Profile::FirstParty
    };
    let bytes = ans
        .as_ref()
        .map(|f| r::encode_frame(p, f))
        .unwrap_or_default();
    record(
        2,
        sandbox as u64 + 2 * zero as u64,
        b,
        &[],
        status(&ans),
        &bytes,
        &[
            q.items_used() as u64,
            q.alloc_used() as u64,
            q.strings_used() as u64,
        ],
    );
    ans
}
fn observe(g: &r::WidgetCellGraph) -> Tape {
    let mut t = Tape::default();
    t.count(g.last_turn_ops);
    for v in g.cell_values() {
        t.val(v)
    }
    for i in 0..g.calcs.len() {
        t.val(g.calc_value(i as u16).unwrap())
    }
    for i in 0..g.series.len() {
        let a = g.series_points(i as u16).unwrap();
        t.count(a.len());
        for v in a {
            t.put(v.x.to_bits());
            t.put(v.y.to_bits())
        }
    }
    t
}
fn graph(op: u8, arg: u64, t: Tape, err: u32, g: Option<&r::WidgetCellGraph>) {
    let ans = g.map(observe).unwrap_or_default();
    record(op, arg, &t.data, &t.words, err, &ans.data, &ans.words)
}
mod tap {
    use super::{graph, r, record, status, CumulativeBudget, Tape};
    pub use exact_sdui_wire::*;
    macro_rules! style_name{
        ($($lookup:ident:$n:literal),*)=>{$(pub fn $lookup(s:&str)->Option<u8>{
            let v=StylePreset::$lookup(s);
            record(25,$n,s.as_bytes(),&[],0,&[],&[v.unwrap_or(255)as u64]);v
        })*}
    }
    style_name!(surface_from_name:0,tone_from_name:1,emphasis_from_name:2,spacing_from_name:3,align_from_name:5);
    pub fn unpack(w: u32) -> Result<StylePreset, WireError> {
        let a = StylePreset::unpack(w);
        let x = a
            .map(|v| {
                u64::from_le_bytes([
                    v.surface, v.tone, v.emphasis, v.padding, v.gap, v.align, 0, 0,
                ])
            })
            .unwrap_or(u64::MAX);
        record(26, w.into(), &[], &[], status(&a), &[], &[x]);
        a
    }
    pub fn encode_frame(p: Profile, f: &Frame) -> Vec<u8> {
        super::encode(p, f, false).unwrap()
    }
    pub fn try_encode_frame(p: Profile, f: &Frame) -> Result<Vec<u8>, WireError> {
        super::encode(p, f, true)
    }
    pub fn decode_x3rs(b: &[u8], q: &mut CumulativeBudget) -> Result<Frame, WireError> {
        super::decode(b, q, false, false)
    }
    pub fn decode_x3wd(b: &[u8], q: &mut CumulativeBudget) -> Result<Frame, WireError> {
        super::decode(b, q, true, false)
    }
    pub fn zero_items(b: &[u8], q: &mut CumulativeBudget) -> Result<Frame, WireError> {
        super::decode(b, q, true, true)
    }
    pub fn compute_skeleton_id(b: &[u8]) -> u64 {
        let id = r::compute_skeleton_id(b);
        record(3, id, b, &[], 0, &[], &[]);
        id
    }
    pub fn format_number(x: f64, f: NumFmt) -> String {
        let s = r::format_number(x, f);
        record(4, f as u64, &[], &[x.to_bits()], 0, s.as_bytes(), &[]);
        s
    }
    pub fn encode_widget_event_json(fields: &[(&str, &ScalarValue)]) -> Result<String, WireError> {
        let mut t = Tape::default();
        for (k, v) in fields {
            t.text(k);
            t.val(v)
        }
        let ans = r::encode_widget_event_json(fields);
        record(
            5,
            0,
            &t.data,
            &t.words,
            status(&ans),
            ans.as_deref().unwrap_or("").as_bytes(),
            &[],
        );
        ans
    }
    pub fn encode_length_prefixed_event(a: &str, b: &str) -> Result<Vec<u8>, WireError> {
        let ans = r::encode_length_prefixed_event(a, b);
        record(
            6,
            a.len() as u64,
            [a, b].concat().as_bytes(),
            &[],
            status(&ans),
            ans.as_deref().unwrap_or(&[]),
            &[],
        );
        ans
    }
    pub fn decode_length_prefixed_event(b: &[u8]) -> Result<(String, String), WireError> {
        let ans = r::decode_length_prefixed_event(b);
        let mut t = Tape::default();
        if let Ok((a, p)) = &ans {
            t.text(a);
            t.text(p)
        }
        record(7, 0, b, &[], status(&ans), &t.data, &t.words);
        ans
    }
    #[derive(Debug, PartialEq)]
    pub struct StylePresetTable(r::StylePresetTable);
    impl StylePresetTable {
        pub fn new() -> Self {
            record(8, 0, &[], &[], 0, &[], &[]);
            Self(r::StylePresetTable::new())
        }
        pub fn intern(&mut self, v: StylePreset) -> Result<u16, WireError> {
            let raw = u64::from_le_bytes([
                v.surface, v.tone, v.emphasis, v.padding, v.gap, v.align, 0, 0,
            ]);
            let ans = self.0.intern(v);
            record(
                9,
                raw,
                &[],
                &[],
                status(&ans),
                &self.0.encode(),
                &[ans.unwrap_or(0).into()],
            );
            ans
        }
        pub fn encode(&self) -> Vec<u8> {
            self.0.encode()
        }
        pub fn get_word(&self, i: u16) -> u32 {
            let w = self.0.get_word(i);
            record(11, i.into(), &[], &[], 0, &[], &[w.into()]);
            w
        }
        pub fn decode(b: &[u8]) -> Result<Self, WireError> {
            let ans = r::StylePresetTable::decode(b);
            let v = ans
                .as_ref()
                .map(|t| t.entries().iter().map(|x| *x as u64).collect::<Vec<_>>())
                .unwrap_or_default();
            record(10, 0, b, &[], status(&ans), &[], &v);
            ans.map(Self)
        }
    }
    pub fn encode_stream_frame(b: &[u8]) -> Vec<u8> {
        encode_stream([b])
    }
    pub fn encode_stream<'a>(frames: impl IntoIterator<Item = &'a [u8]>) -> Vec<u8> {
        let f: Vec<_> = frames.into_iter().collect();
        let mut t = Tape::default();
        for b in &f {
            t.bytes(b)
        }
        let ans = r::encode_stream(f);
        record(12, 0, &t.data, &t.words, 0, &ans, &[]);
        ans
    }
    fn pushed(
        b: &[u8],
        err: u32,
        pings: usize,
        frames: &[(Frame, Vec<u8>)],
        total: u64,
        other: u64,
    ) {
        let mut t = Tape::default();
        t.put(total);
        t.put(other);
        t.count(pings);
        t.count(frames.len());
        for (f, raw) in frames {
            t.bytes(raw);
            t.bytes(&r::encode_frame(
                if raw.starts_with(b"X3WD") {
                    Profile::Sandboxed
                } else {
                    Profile::FirstParty
                },
                f,
            ))
        }
        record(14, 0, b, &[], err, &t.data, &t.words)
    }
    pub struct StreamDecoder(r::StreamDecoder);
    impl StreamDecoder {
        pub fn new(p: Profile) -> Self {
            record(13, p as u64, &[], &[], 0, &[], &[]);
            Self(r::StreamDecoder::new(p))
        }
        pub fn saw_done(&self) -> bool {
            self.0.saw_done()
        }
        pub fn push(&mut self, b: &[u8]) -> Result<Vec<(Frame, Vec<u8>)>, WireError> {
            let a = self.0.push(b);
            pushed(
                b,
                status(&a),
                0,
                a.as_deref().unwrap_or(&[]),
                self.0.frames_decoded() as u64,
                self.0.saw_done() as u64,
            );
            a
        }
        pub fn finish(&mut self) -> Result<(), WireError> {
            let a = self.0.finish();
            record(15, 0, &[], &[], status(&a), &[], &[]);
            a
        }
    }
    pub struct PushStreamDecoder(r::PushStreamDecoder);
    impl PushStreamDecoder {
        pub fn new() -> Self {
            record(13, 2, &[], &[], 0, &[], &[]);
            Self(r::PushStreamDecoder::new())
        }
        pub fn reset(&mut self) {
            record(16, 0, &[], &[], 0, &[], &[]);
            self.0.reset()
        }
        pub fn frames_decoded(&self) -> u64 {
            self.0.frames_decoded()
        }
        pub fn keepalives_received(&self) -> u64 {
            self.0.keepalives_received()
        }
        pub fn push(&mut self, b: &[u8]) -> Result<PushChunkOutput, WireError> {
            let a = self.0.push(b);
            let empty = PushChunkOutput::default();
            let v = a.as_ref().unwrap_or(&empty);
            pushed(
                b,
                status(&a),
                v.keepalives,
                &v.frames,
                self.frames_decoded(),
                self.keepalives_received(),
            );
            a
        }
    }
    #[derive(Debug, Clone)]
    pub struct WidgetCellGraph(pub r::WidgetCellGraph);
    impl std::ops::Deref for WidgetCellGraph {
        type Target = r::WidgetCellGraph;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }
    impl WidgetCellGraph {
        pub fn build(
            c: Vec<CellDef>,
            t: Vec<StaticTable>,
            k: Vec<CalcDef>,
            s: Vec<SeriesDef>,
        ) -> Result<Self, WireError> {
            let mut input = Tape::default();
            input.defs(&c, &t, &k, &s);
            let a = r::WidgetCellGraph::build(c, t, k, s);
            graph(17, 0, input, status(&a), a.as_ref().ok());
            a.map(Self)
        }
        pub fn apply_assignments(&mut self, ops: &[AssignOp]) -> Result<(), WireError> {
            let mut t = Tape::default();
            t.ops(ops);
            let a = self.0.apply_assignments(ops);
            graph(18, 0, t, status(&a), Some(self));
            a
        }
        pub fn set_cell(&mut self, i: u16, v: ScalarValue) -> Result<bool, WireError> {
            let mut t = Tape::default();
            t.val(&v);
            let a = self.0.set_cell(i, v);
            graph(
                19,
                i as u64 + 65536 * a.unwrap_or(false) as u64,
                t,
                status(&a),
                Some(self),
            );
            a
        }
        pub fn snapshot(&self) -> Vec<(String, ScalarValue)> {
            let pairs = self.0.snapshot();
            let mut t = Tape::default();
            t.count(pairs.len());
            for (n, v) in &pairs {
                t.text(n);
                t.val(v)
            }
            record(27, 0, &[], &[], 0, &t.data, &t.words);
            pairs
        }
        pub fn migrate_from(&mut self, s: &[(String, ScalarValue)]) -> Result<(), WireError> {
            let mut t = Tape::default();
            t.count(s.len());
            for (name, v) in s {
                t.text(name);
                t.val(v)
            }
            let a = self.0.migrate_from(s);
            graph(20, 0, t, status(&a), Some(self));
            a
        }
    }
}
include!(concat!(env!("TMPDIR"), "/cases.rs"));
mod math;
mod edges;
mod sir;
fn main() {
    cases::harvest();
    record(0, 6, b"boundary_and_seeded", &[], 0, &[], &[]);
    math::capture();
    edges::deep();
    edges::names();
    sir::capture();
    edges::events();
    edges::frames();
    edges::turns();
    edges::numeric();
    let mut x = 0x5d01u64;
    for i in 0..32 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        tap::format_number(f64::from_bits(x), NumFmt::from_tag(i % 10).unwrap());
        tap::compute_skeleton_id(&x.to_le_bytes());
        let p = if i % 2 == 0 {
            Profile::Sandboxed
        } else {
            Profile::FirstParty
        };
        let f = Frame::AppendRow {
            table_idx: i.into(),
            values: vec![
                ScalarValue::Number(f64::from_bits(x)),
                ScalarValue::Bool(i % 2 == 0),
                ScalarValue::Str("λ".into()),
            ],
        };
        let mut b = tap::try_encode_frame(p, &f).unwrap();
        if i % 3 == 0 {
            b.truncate(i as usize % b.len())
        }
        if i % 3 == 1 {
            let j = x as usize % b.len();
            b[j] ^= 255
        }
        let mut q = if i % 2 == 0 {
            DecodeBudget::sandboxed_widget().track()
        } else {
            DecodeBudget::first_party_remote().track()
        };
        let _ = decode(&b, &mut q, i % 2 == 0, false);
    }
    for n in [0, 1024, 1025, 4096, 4097] {
        let _ = tap::encode_widget_event_json(&[("k", &ScalarValue::Str("x".repeat(n)))]);
        let _ = tap::encode_length_prefixed_event("a", &"x".repeat(n));
    }
    for n in [5, 63, 64, 65] {
        let f = Frame::WidgetEvent {
            action: "x".repeat(n),
            payload_json: "{}".into(),
        };
        let _ = tap::try_encode_frame(Profile::Sandboxed, &f);
    }
    use FormulaExpr::*;
    let num = |n| Lit(ScalarValue::Number(n));
    let cell = CellDef {
        name: "x".into(),
        init: ScalarValue::Number(2.0),
    };
    let table = StaticTable {
        name: "t".into(),
        cols: vec!["v".into()],
        rows: vec![vec![ScalarValue::Number(2.)], vec![ScalarValue::Number(3.)]],
    };
    let mut calcs = vec![];
    for i in 0..12 {
        let f = MathFn::from_tag(i).unwrap();
        let args = match i {
            1 | 2 | 7 | 11 => vec![Cell(0), num(2.25)],
            3 => vec![Cell(0), num(-2.), num(4.)],
            _ => vec![Cell(0)],
        };
        calcs.push(CalcDef {
            name: format!("math{i}"),
            expr: Math(f, args),
        });
        calcs.push(CalcDef {
            name: format!("bin{i}"),
            expr: Binary(
                BinaryOp::from_tag(i).unwrap(),
                Box::new(Cell(0)),
                Box::new(num(2.)),
            ),
        });
    }
    for (i, e) in [
        Unary(UnaryOp::Neg, Box::new(Cell(0))),
        Unary(UnaryOp::Not, Box::new(Cell(0))),
        TableLookup {
            table: 0,
            col: 0,
            row_idx: Box::new(Cell(0)),
        },
        TableCount {
            table: 0,
            col: 0,
            op: BinaryOp::Eq,
            rhs: Box::new(Cell(0)),
        },
        Interp(vec![
            InterpPart::Literal("v=".into()),
            InterpPart::Expr(Format(Box::new(Cell(0)), NumFmt::Usd)),
        ]),
        Ternary(Box::new(Cell(0)), Box::new(num(1.)), Box::new(num(0.))),
    ]
    .into_iter()
    .enumerate()
    {
        calcs.push(CalcDef {
            name: format!("other{i}"),
            expr: e,
        })
    }
    let frame = Frame::Skeleton {
        skeleton_id: 43,
        version: 2,
        cells: vec![cell.clone()],
        tables: vec![table.clone()],
        calcs: calcs.clone(),
        series: vec![],
        nodes: vec![],
        style_ir: b"SIR1\0\0\0\0\0\0\0\0".to_vec(),
    };
    let enc = tap::try_encode_frame(Profile::FirstParty, &frame).unwrap();
    tap::decode_x3rs(&enc, &mut DecodeBudget::first_party_remote().track()).unwrap();
    let mut g = tap::WidgetCellGraph::build(vec![cell], vec![table], calcs, vec![]).unwrap();
    for x in [
        -2.,
        0.,
        1.,
        0.75,
        3.14159,
        700.,
        -700.,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
        f64::MAX,
        f64::NAN,
    ] {
        g.set_cell(0, ScalarValue::Number(x)).unwrap();
    }
    let _ = g.set_cell(0, ScalarValue::Bool(true));
    let _ = g.apply_assignments(&[AssignOp {
        target_cell: 0,
        expr: Calc(300),
    }]);
    let _ = g.set_cell(0, ScalarValue::Number(4.));

    let mut expr = LoopVar;
    for _ in 0..10 {
        expr = Unary(UnaryOp::Neg, Box::new(expr))
    }
    let series = SeriesDef {
        name: "s".into(),
        from: num(0.),
        to: Cell(0),
        max_points: 120,
        x_expr: expr.clone(),
        y_expr: expr,
    };
    let mut g = tap::WidgetCellGraph::build(
        vec![CellDef {
            name: "limit".into(),
            init: ScalarValue::Number(1.),
        }],
        vec![],
        vec![],
        vec![series.clone(), series],
    )
    .unwrap();
    let _ = g.set_cell(0, ScalarValue::Number(120.));
    let _ = g.set_cell(0, ScalarValue::Number(2.));
    let _ = g.snapshot();
    for x in [0, u32::MAX, 0x10000, 0x300321] {
        let _ = tap::unpack(x);
    }
}

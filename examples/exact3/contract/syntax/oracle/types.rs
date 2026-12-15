// Display vectors for borrowed type rows. The expected spelling is always
// the pinned crate's Display, including std's escaping of enum strings.
use contract_syntax::{IdCarrier, Span, TypeExpr as T};
use std::io::Write;
use std::num::NonZeroU32;

#[derive(Default)]
struct Doc {
    rows: Vec<u32>,
    cells: Vec<u64>,
    ranges: Vec<u32>,
    edges: Vec<u32>,
    bytes: Vec<u8>,
}
impl Doc {
    fn range(&mut self, start: usize, end: usize) -> u32 {
        let id = self.ranges.len() / 2;
        self.ranges.extend([start as u32, end as u32]);
        id as u32
    }
    fn text(&mut self, word: &str) -> u32 {
        let start = self.bytes.len();
        self.bytes.extend(word.as_bytes());
        self.range(start, self.bytes.len())
    }
    fn list(&mut self, words: Vec<u32>) -> u32 {
        let start = self.edges.len();
        self.edges.extend(words);
        self.range(start, self.edges.len())
    }
    fn ty(&mut self, t: &T) -> u32 {
        let (tag, mut fields) = match t {
            T::Enum(v, _) => {
                let ss = v.iter().map(|w| self.text(w)).collect();
                (0, vec![self.list(ss)])
            }
            T::Id(s, c, _) => (1, vec![self.text(s), *c as u32]),
            T::Named(s, _) => (2, vec![self.text(s)]),
            T::Option(t, _) => (3, vec![self.ty(t)]),
            T::List(t, _) => (4, vec![self.ty(t)]),
            T::BoundedList(t, n, _) => (5, vec![self.ty(t), n.get()]),
            T::Action(Some(params), _) => {
                let ps = params.iter().map(|p| self.ty(p)).collect();
                (6, vec![self.list(ps)])
            }
            T::Action(None, _) => (6, vec![u32::MAX]),
            T::Infer(_) => (7, vec![]),
        };
        fields.push(0); // span isn't inspected by Display
        let i = self.rows.len() / 4;
        let a = self.cells.len();
        self.cells.extend(fields.into_iter().map(u64::from));
        self.rows
            .extend([38, tag, a as u32, self.cells.len() as u32]);
        i as u32
    }
}
fn emit_table() {
    let mut previous = false;
    println!("// Boundaries of scalars escaped as Unicode by the pinned Rust Debug.");
    print!("const CS_DEBUG_RANGES: Slice[u8]=b\"");
    for i in 0u32..=0x10ffff {
        let Some(c) = char::from_u32(i) else { continue };
        let escape = format!("{:?}", c.to_string()).starts_with("\"\\u{");
        if escape != previous {
            for b in i.to_le_bytes() {
                print!("\\x{b:02x}");
            }
            previous = escape;
        }
    }
    println!("\"");
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("ranges") {
        return emit_table();
    }
    let s = Span::point(1, 1);
    let mut v = vec![
        T::Infer(s),
        T::Named("Item".into(), s),
        T::Id("Entity".into(), IdCarrier::Number, s),
        T::Id("Å".into(), IdCarrier::String, s),
        T::Enum(vec![], s),
        T::Enum(
            vec![
                "".into(),
                "a\0\n\t\r\"'\\\x01".into(),
                "é🙂\u{301}\u{200d}\u{80}\u{10ffff}".into(),
            ],
            s,
        ),
        T::Action(None, s),
        T::Action(Some(vec![]), s),
    ];
    v.push(T::Action(Some(v.clone()), s));
    for n in [1, 9, 10, 1024, u32::MAX] {
        let t = T::BoundedList(
            Box::new(v.last().unwrap().clone()),
            NonZeroU32::new(n).unwrap(),
            s,
        );
        v.push(T::Option(Box::new(T::List(Box::new(t), s)), s));
    }
    let mut state = 0xdec0deu32;
    for _ in 0..96 {
        let mut words = vec![];
        for _ in 0..5 {
            let mut word = String::new();
            for _ in 0..10 {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                if let Some(c) = char::from_u32(state % 0x110000) {
                    word.push(c);
                }
            }
            words.push(word);
        }
        v.push(T::Enum(words, s));
    }
    let mut out = std::fs::File::create("types.bin").unwrap();
    for t in &v {
        let mut d = Doc::default();
        let root = d.ty(t);
        let expected = t.to_string();
        for n in [
            root as usize,
            d.rows.len(),
            d.cells.len(),
            d.ranges.len(),
            d.edges.len(),
            d.bytes.len(),
            expected.len(),
        ] {
            out.write_all(&(n as u32).to_le_bytes()).unwrap();
        }
        for word in d
            .rows
            .into_iter()
            .chain(d.cells.into_iter().map(|w| w as u32))
            .chain(d.ranges)
            .chain(d.edges)
        {
            out.write_all(&word.to_le_bytes()).unwrap();
        }
        out.write_all(&d.bytes).unwrap();
        out.write_all(expected.as_bytes()).unwrap();
    }
    println!("{} type display vectors", v.len());
}

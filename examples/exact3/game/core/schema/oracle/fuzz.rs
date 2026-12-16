// Fixed seed, no host randomness. Each iteration compares both row API
// modes, the two registration grammars and both diagnostic renderers.
use data::{DecodeError, Field, Record, Shape, Str, Writer};
use exact_game_core::*;
#[allow(dead_code, unused_imports)]
mod gc {
    include!(env!("SCHEMA_ABI"));
}
include!("adapter/shapes.rs");
include!("adapter/transport.rs");

const CASES: u32 = 1_000_000;
struct Stream(u64);
impl Stream {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.next() as usize) % n
    }
}
#[derive(Clone, Copy, Data)]
enum Choice {
    Empty,
    Value(u16),
    Nested(Option<[u8; 2]>),
}
#[derive(Clone, Copy, Data)]
struct Item {
    flag: bool,
    choice: Choice,
    label: Option<Str<8>>,
}
#[derive(Clone, Copy, Data)]
struct Numbers {
    bytes: [i16; 2],
    enabled: bool,
}
#[derive(Clone, Copy, Data)]
struct Strings {
    a: Str<255>,
    b: Str<255>,
}
#[derive(Clone, Copy, Data)]
struct Source(u32);
#[derive(Clone, Copy)]
struct Output;
impl Rebuild for Output {
    const READS: &'static [u64] = &[Source::ID];
    fn rebuild(_: &mut World, _: Cleared<'_>) {}
}
components! {saved: [Item, Numbers, Strings], derived: [Output], resources: [Source]}
fn item(r: &mut Stream, out: &mut Vec<u8>) {
    out.push(r.pick(2) as u8);
    let tag = r.pick(3) as u32;
    out.extend(tag.to_le_bytes());
    if tag == 1 {
        out.extend((r.next() as u16).to_le_bytes());
    }
    if tag == 2 {
        let some = r.pick(2) as u8;
        out.push(some);
        if some != 0 {
            out.extend((r.next() as u16).to_le_bytes());
        }
    }
    let label = r.pick(2) as u8;
    out.push(label);
    if label != 0 {
        let texts = ["", "\0\n", "❤️", "abcdefgh", "μ", "\r\n\t", "x"];
        let text = texts[r.pick(texts.len())];
        out.extend((text.len() as u32).to_le_bytes());
        out.extend(text.as_bytes());
    }
}

fn corrupt(r: &mut Stream, i: u32, bytes: &mut Vec<u8>) {
    let n = bytes.len();
    match r.pick(12) {
        0 => bytes.truncate(r.pick(n + 1)),
        1 => bytes.push(r.next() as u8),
        2 if n > 0 => bytes[r.pick(n)] = r.next() as u8,
        3 if n >= 4 => bytes[..4].fill(255),
        4 if n >= 5 => bytes[1..5].copy_from_slice(&(i % 256).to_le_bytes()),
        5 if n > 0 => bytes[n - 1] = 0xff,
        6 => {
            bytes.clear();
            for _ in 0..r.pick(32) {
                bytes.push(r.next() as u8);
            }
        }
        _ => (),
    }
}

struct Plan {
    header: Vec<u8>,
    caps: Vec<u32>,
    payload: u64,
    id: u64,
}
impl Plan {
    fn new(shape: Shape, payload: u64, id: u64) -> Self {
        let mut h = Writer::new();
        shape.encode(&mut h);
        let mut caps = vec![];
        capacities(&shape, &mut caps);
        Self {
            header: h.into_bytes(),
            caps,
            payload,
            id,
        }
    }
    fn check(
        &self,
        i: u32,
        n: u32,
        src: &[u8],
        store: bool,
        want: Result<Vec<u8>, DecodeError>,
    ) -> bool {
        let mut nodes = vec![0; 8 * self.caps.len()];
        let mut dst = vec![0; src.len()];
        let res = gc::gc_registration_read_rows(
            &self.header,
            &self.caps,
            n,
            src,
            store,
            self.payload,
            64,
            &mut nodes,
            &mut dst,
        );
        let row = res.unwrap_or_else(|e| {
            panic!(
                "case {i} store={store} n={n} shape={:?} src={src:?} {e:?}",
                self.header
            )
        });
        // The second implementation uses a declared graph, a reader
        // and writer and an unpublished journal of canonical byte spans.
        let mut bytes = vec![0; src.len()];
        let mut run = [0; 12];
        let planned =
            gc::gc_registration_plan_rows(n, src.len() as u64, self.payload, 64, &mut run).unwrap();
        if store && planned.code != 0 {
            assert_eq!(
                (planned.code, planned.at, planned.why),
                (row.code, row.at, row.why)
            );
        } else {
            let got = gc::gc_schema_declared(
                &self.header,
                &self.caps,
                src,
                self.id,
                self.payload / 64,
                &[8, 64, 64 + self.payload],
                n,
                &mut vec![0; 12 + 8 * self.header.len()],
                &mut vec![0; src.len()],
                &mut bytes,
            )
            .unwrap();
            let at = if store && n != 0 && matches!(got.code, 1 | 2) {
                got.at + 12
            } else {
                got.at
            };
            assert!(
                got.code == row.code
                    && match got.code {
                        0 => got.written == row.written && bytes == dst,
                        1 => at == row.at,
                        2 => at == row.at && got.why == row.why,
                        5 | 6 => got.ty == row.ty && got.tag == row.tag,
                        _ => false,
                    },
                "case {i} store={store} n={n} shape={:?} src={src:?} {got:?} expected {row:?}",
                self.header
            );
        }
        let got = match row.code {
            0 => {
                dst.truncate(row.written as usize);
                Ok(dst)
            }
            1 => Err(DecodeError::End {
                at: row.at as usize,
            }),
            2 => Err(DecodeError::Invalid {
                at: row.at as usize,
                what: match row.why {
                    1 => "a bool",
                    2 => "a length within the bytes",
                    3 => "a count within the bytes",
                    4 => "UTF-8",
                    5 => "the end of the value",
                    6 => "a growing list whose items encode to at least one byte",
                    7 => "no row",
                    9 => "table row count exceeds remaining input bytes",
                    10 => "table allocation exceeds remaining input budget",
                    _ => "unexpected shape error",
                },
            }),
            5 => Err(DecodeError::UnknownVariant {
                ty: row.ty,
                tag: row.tag,
            }),
            6 => Err(DecodeError::TooLong {
                capacity: row.ty as usize,
                len: row.tag as usize,
            }),
            x => panic!(
                "case {i} store={store} n={n} shape={:?} src={src:?} code={x}",
                self.header
            ),
        };
        assert_eq!(
            got, want,
            "case {i} store={store} n={n} shape={:?} src={src:?}",
            self.header
        );
        got.is_ok()
    }
}
fn decode<T: Data>(src: &[u8]) -> Result<Vec<u8>, DecodeError> {
    data::decode::<T>(src).map(|x| data::encode(&x))
}
fn rows(r: &mut Stream) -> [u32; 2] {
    let reg = Registration::new().list(list());
    let plans = [Item::ID, Numbers::ID, Strings::ID].map(|id| {
        let (entry, shape) = reg.saved_column(id).unwrap();
        Plan::new(shape, (entry.kind)(64).page_bytes(), id)
    });
    let types = [
        Item::shape(),
        Vec::<Option<u16>>::shape(),
        Str::<8>::shape(),
        f32::shape(),
        f64::shape(),
        data::Seq::<u16, 4>::shape(),
    ];
    let typed = types.map(|shape| Plan::new(shape, 0, 0));
    let mut store = 0;
    let mut plain = 0;
    let mut src = vec![];
    for i in 0..CASES {
        src.clear();
        let kind = r.pick(6);
        match kind {
            0 => item(r, &mut src),
            1 | 5 => {
                let len = r.pick(7) as u32;
                src.extend(len.to_le_bytes());
                for _ in 0..len {
                    if kind == 1 {
                        let bit = r.pick(2) as u8;
                        src.push(bit);
                        if bit == 0 {
                            continue;
                        }
                    }
                    src.extend((r.next() as u16).to_le_bytes());
                }
            }
            2 => {
                let len = r.pick(11);
                src.extend((len as u32).to_le_bytes());
                for _ in 0..len {
                    src.push(r.pick(128) as u8);
                }
            }
            3 => src.extend((r.next() as u32).to_le_bytes()),
            _ => src.extend(r.next().to_le_bytes()),
        }
        corrupt(r, i, &mut src);
        let result = match kind {
            0 => decode::<Item>(&src),
            1 => decode::<Vec<Option<u16>>>(&src),
            2 => decode::<Str<8>>(&src),
            3 => decode::<f32>(&src),
            4 => decode::<f64>(&src),
            _ => decode::<data::Seq<u16, 4>>(&src),
        };
        plain += typed[kind].check(i, 1, &src, false, result) as u32;
        src.clear();
        let k = r.pick(3);
        let n = if i % 101 == 0 {
            [63, 64, 65, 66][r.pick(4)]
        } else {
            r.pick(5) as u32
        };
        for _ in 0..n {
            match k {
                0 => item(r, &mut src),
                1 => {
                    src.extend((r.next() as u32).to_le_bytes());
                    src.push(r.pick(2) as u8);
                }
                _ => {
                    for _ in 0..2 {
                        let len = match r.pick(32) {
                            0 => 255,
                            1 => 256,
                            _ => r.pick(4),
                        };
                        src.extend((len as u32).to_le_bytes());
                        for _ in 0..len {
                            src.push(r.pick(128) as u8);
                        }
                    }
                }
            }
        }
        corrupt(r, i, &mut src);
        let id = [Item::ID, Numbers::ID, Strings::ID][k];
        let mut dst = Writer::new();
        let result = reg.read_rows(id, n, &src, &mut dst).unwrap().map(|bytes| {
            assert_eq!(bytes, dst.as_bytes().len());
            dst.into_bytes()
        });
        store += plans[k].check(i, n, &src, true, result) as u32;
    }
    [plain, store]
}

fn record(id: u64, name: &'static str, shapes: Vec<Shape>) -> Shape {
    let fields = shapes
        .into_iter()
        .enumerate()
        .map(|(i, shape)| Field {
            tag: i as u32,
            name: "x",
            shape,
            default: None,
        })
        .collect();
    Shape::Record(Record {
        id,
        name,
        fields,
        retired: Default::default(),
    })
}
fn layouts(r: &mut Stream) -> u32 {
    let check = audit_layout();
    let mut accepted = 0;
    for i in 0..CASES {
        let id = r.next();
        let kind = match r.pick(5) {
            0 => Shape::U32,
            1 => Shape::Str(data::Cap(8)),
            2 => Shape::Array(Box::new(Shape::U8), r.next() as u32),
            3 => Shape::Bool,
            _ => Shape::Seq(Box::new(Shape::F64), data::Cap::NONE),
        };
        let a = record(id, "first", vec![kind]);
        let mut b = match r.pick(4) {
            0 => a.clone(),
            1 => record(r.next(), "other", vec![]),
            2 => record(id, "other", vec![Shape::U8]),
            _ => record(id, "other", vec![]),
        };
        for _ in 0..r.pick(6) {
            b = Shape::Option(Box::new(b));
        }
        let shape = record(r.next(), "outer", vec![a, b]);
        let mut w = Writer::new();
        shape.encode(&mut w);
        let src = w.as_bytes();
        let k = gc::gc_schema_check_layouts(src, false, &mut vec![0; src.len() * 3])
            .unwrap_or_else(|e| panic!("layout {i} {src:?} {e:?}"));
        match check(shape) {
            Ok(()) => {
                assert_eq!(k.code, 0, "layout {i} {src:?}");
                accepted += 1;
            }
            Err(SimError::DuplicateId {
                name: "other",
                other: "first",
            }) => assert_eq!((k.code, k.first, k.second), (4, 2, 1), "layout {i} {src:?}"),
            Err(e) => panic!("layout {i} {src:?} {e:?}"),
        }
    }
    accepted
}

fn admission(r: &mut Stream, names: &[&'static str]) -> u32 {
    // Registration retains static lists. Bound the fixture pool independently
    // of the number of cases. Some lists intentionally share ids or columns.
    let pool: Vec<&'static List> = (0..128)
        .map(|i| {
            let cols = match i % 5 {
                0 => &list().columns[..1],
                1 => &list().columns[1..3],
                2 | 3 => &list().columns[3..],
                _ => &[][..],
            };
            &*Box::leak(Box::new(List {
                id: ListId(100 + i % 48),
                name: names[i as usize],
                path: "fuzz",
                columns: cols,
                looks: &[],
                resources: if matches!(i % 5, 2 | 4) {
                    list().resources
                } else {
                    &[]
                },
                cues: &[],
                deadlines: None,
            }))
        })
        .collect();
    let mut accepted = 0;
    for i in 0..CASES {
        let hz = match r.pick(16) {
            0 => 0,
            1 => 1,
            _ => r.next() as u32,
        };
        let pages = [64, 512, 64, 512, 63, 64, 512][r.pick(7)];
        let mut reg = Registration::new().hz(hz).page_rows(pages);
        for _ in 0..r.pick(9) {
            reg = reg.list(pool[r.pick(pool.len())]);
        }
        let wire = WireLists::lists(reg.lists());
        let mut table = vec![0; wire.words.len() * 2];
        let k = gc::gc_schema_new(hz, pages as u64, &wire.words, &wire.text, 0, &mut table)
            .unwrap_or_else(|e| panic!("admit {i} hz={hz} rows={pages} {:?} {e:?}", wire.words));
        let result = audit_registration(reg);
        let ok = match result {
            Ok((c, s)) => {
                accepted += 1;
                k.code == 0 && k.columns as usize == c && k.resources as usize == s
            }
            Err(SimError::Shape { .. }) => k.code == if hz == 0 { 1 } else { 2 },
            Err(SimError::DerivedReadsUnknown { name, id }) => {
                k.code == 6
                    && wire.names.get(k.first as usize) == Some(&name)
                    && wire.words.get(k.second as usize * 4 + 1) == Some(&id)
            }
            Err(SimError::DuplicateList { name }) => {
                k.code == 3 && wire.names.get(k.first as usize) == Some(&name)
            }
            Err(SimError::DuplicateId { name, other }) => {
                k.code == 4
                    && wire.names.get(k.first as usize) == Some(&name)
                    && wire.names.get(k.second as usize) == Some(&other)
            }
            _ => false,
        };
        assert!(
            ok,
            "admit {i} hz={hz} rows={pages} {:?} {:?} {result:?} K code={} first={} second={}",
            wire.words, wire.text, k.code, k.first, k.second
        );
    }
    accepted
}

enum Owner {
    Core,
    Capability(&'static str),
    None,
}
fn denial(owner: Owner, name: &str) -> String {
    include!(env!("DENIAL_SOURCE"))
}

fn messages(r: &mut Stream, names: &[&'static str]) -> [u32; 2] {
    use SimError::*;
    let mut accepted = [0; 2];
    let mut out = [0u8; 1024];
    for i in 0..CASES {
        let a = names[r.pick(names.len())];
        let b = names[r.pick(names.len())];
        let x = r.next();
        let y = r.next();
        let (tag, error) = match r.pick(8) {
            0 => (3, DuplicateList { name: a }),
            1 => (4, DuplicateId { name: a, other: b }),
            2 => (5, DerivedReadsNothing { name: a }),
            3 => (6, DerivedReadsUnknown { name: a, id: x }),
            4 => (
                7,
                DuplicateCapability {
                    name: a,
                    first: x as usize,
                    second: y as usize,
                },
            ),
            5 => (8, Content { id: x, why: b }),
            6 => (14, Shape { what: b }),
            _ => (15, Pause { field: a, why: b }),
        };
        let owner = r.pick(3) as u32;
        let panic = denial(
            match owner {
                0 => Owner::Core,
                1 => Owner::Capability(b),
                _ => Owner::None,
            },
            a,
        );
        for (index, want) in [error.to_string(), panic].iter().enumerate() {
            let n = want.len();
            let cap = match r.pick(4) {
                0 => n - 1,
                1 => r.pick(n),
                2 => n,
                _ => out.len(),
            };
            let bad = i % 17 == 0;
            let invalid = [0xff, i as u8];
            let name = if bad { &invalid[..] } else { a.as_bytes() };
            let result = if index == 0 {
                gc::gc_schema_message(tag, name, b.as_bytes(), x, y, &mut out[..cap])
            } else {
                gc::gc_engine_denial(owner, name, b.as_bytes(), &mut out[..cap])
            };
            let ok = if bad || cap < n {
                result == Ok(u32::MAX)
            } else {
                accepted[index] += 1;
                result == Ok(n as u32) && &out[..n] == want.as_bytes()
            };
            assert!(ok,"format {i} index={index} cap={cap} tag={tag} owner={owner} a={name:?} b={b:?} x={x} y={y} expected {want:?} got {result:?}");
        }
    }
    accepted
}
fn count(label: &str, n: u32) {
    println!("{label} {n} {}", CASES - n);
}
fn main() {
    count("windows", windows(&mut Stream(0x71cf4552)));
    let mut r = Stream(0x20c3b10d);
    let [typed, stored] = rows(&mut r);
    count("data", typed);
    count("store", stored);
    count("declared", typed);
    count("staged", stored);
    count("layouts", layouts(&mut r));
    let mut names: Vec<&'static str> = vec!["", "\n", "💡", "\0", "\r\n", "\x60", "é", "x"];
    for _ in 0..1024 {
        let mut s = String::new();
        for _ in 0..r.pick(32) {
            s.push(char::from_u32(r.pick(0x110000) as u32).unwrap_or('λ'));
        }
        names.push(Box::leak(s.into_boxed_str()));
    }
    count("admission", admission(&mut r, &names));
    let [errors, denials] = messages(&mut r, &names);
    count("messages", errors);
    count("denials", denials);
    count("payload", payloads(&mut r));
    count("slots", slots(&mut r));
    count("games", bindings(&mut r));
    count("rebuild", columns(&mut r));
    arguments(&mut r);
    selections(&mut r);
    digests(&mut r);
    edges(&mut r);
}

// A byte-owned type like save/resource_work.rs::Wide. The other type is
// a distinct registered resource, including when both values are empty.
#[derive(Clone)]
struct Blob<const KIND: bool>(Vec<u8>);
impl<const KIND: bool> AnyResource for Blob<KIND> {
    fn clone_rc(&self) -> std::rc::Rc<dyn AnyResource> {
        std::rc::Rc::new(self.clone())
    }
    fn encode(&self, w: &mut Writer) {
        w.raw(&self.0);
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
fn payloads(r: &mut Stream) -> u32 {
    let mut accepted = 0;
    for i in 0..CASES {
        let n = match i % 32 {
            0 => 0,
            1 => 1,
            2 => 256,
            _ => r.pick(33),
        };
        let bytes: Vec<_> = (0..n).map(|_| r.next() as u8).collect();
        let kind = if i % 2 == 0 { 0 } else { u64::MAX };
        let expected = if r.pick(4) == 0 { !kind } else { kind };
        let limit = match r.pick(4) {
            0 => n.saturating_sub(1) as u32,
            1 => u32::MAX,
            _ => n as u32,
        };
        let size = match r.pick(5) {
            0 => n.saturating_sub(1),
            1 => n + 1,
            _ => n,
        };
        let present = r.pick(4) != 0;
        let stored: Option<Box<dyn AnyResource>> = if !present || n > limit as usize {
            None
        } else if kind == 0 {
            Some(Box::new(Blob::<false>(bytes.clone())))
        } else {
            Some(Box::new(Blob::<true>(bytes.clone())))
        };
        let typed = stored
            .as_deref()
            .and_then(|v| {
                if expected == 0 {
                    v.as_any().downcast_ref::<Blob<false>>().map(|b| &b.0)
                } else {
                    v.as_any().downcast_ref::<Blob<true>>().map(|b| &b.0)
                }
            })
            .filter(|v| v.len() == size);
        let mut dst = vec![0x55; size];
        let got = gc::gc_schema_resource_value(kind, expected, present, &bytes, limit, &mut dst);
        let valid = match typed {
            Some(value) => {
                accepted += 1;
                &dst == value
            }
            None => dst.iter().all(|b| *b == 0x55),
        };
        assert!(got == Ok(typed.is_some()) && valid,
            "payload {i} kind={kind} expected={expected} present={present} bytes={bytes:?} limit={limit} size={size} got {got:?} {dst:?}");
    }
    accepted
}
fn slots(r: &mut Stream) -> u32 {
    let mut accepted = 0;
    for i in 0..CASES {
        let mut rows = Vec::new();
        let mut resources = Vec::new();
        for list in 0..r.pick(8) as u32 {
            rows.extend([if r.pick(2) == 0 { 0 } else { 7 }, r.next(), 0, 0]);
            rows.extend([1, r.next(), 0, 0]);
            for entry in 0..r.pick(6) as u32 {
                let id = r.next();
                rows.extend([3, id, 0, 0]);
                resources.push((list, entry, id));
            }
            rows.extend([4, r.next(), 0, 0]);
        }
        let index = if i % 11 == 0 {
            u32::MAX
        } else {
            r.pick(resources.len() + 2) as u32
        };
        let want = resources.get(index as usize).copied();
        accepted += u32::from(want.is_some());
        let got = gc::gc_schema_resource_slot(&rows, index).map(|b| (b.list, b.entry, b.kind));
        assert_eq!(
            got,
            Ok(want.unwrap_or((u32::MAX, 0, 0))),
            "slot {i} rows={rows:?} ordinal={index}"
        );
    }
    accepted
}

// Field's compiled member counts stay fixed while the qualified name,
// pool order, ID, width and destination limits vary independently.
fn bindings(r: &mut Stream) -> u32 {
    let pose = Registration::new().lists()[0];
    let mut accepted = 0;
    for i in 0..CASES {
        let n = if i % 23 == 0 { 0 } else { 1 + r.pick(38) };
        let name: Vec<_> = (0..n).map(|_| r.next() as u8).collect();
        let id = data::fnv1a(&name);
        let mut catalog = [pose.id.0, pose.columns.len() as u64, 0, 0, id, 1, 1, 0];
        let first = r.pick(2);
        if first == 1 {
            catalog.rotate_left(4);
        }
        let mut shape = [0xff; 2];
        let mut len = 8;
        let mut cap = 1;
        let mut tag = 1;
        let fault = r.pick(10);
        match fault {
            0 => tag = u32::MAX,
            1 => len = r.pick(8),
            2 => cap = 0,
            3 | 4 => catalog[r.pick(8)] ^= 1u64 << r.pick(64),
            _ => {}
        }
        let got = gc::gc_schema_game(tag, &name, &catalog[..len], &mut shape[..cap]).unwrap();
        let ok = fault >= 5 && n != 0 && id != pose.id.0;
        if ok {
            accepted += 1;
            assert_eq!(
                (
                    got.count,
                    got.first,
                    got.second,
                    got.hz,
                    got.page_rows,
                    got.written,
                    shape
                ),
                (2, first as u32, 1 - first as u32, 60, 512, 1, [3, 255]),
                "game {i} {name:?} {catalog:?}"
            );
        } else {
            assert_eq!(
                got.count, 0,
                "game {i} tag={tag} {name:?} {catalog:?} len={len} cap={cap}"
            );
        }
    }
    accepted
}

fn columns(r: &mut Stream) -> u32 {
    let mut accepted = 0;
    for i in 0..CASES {
        let body = r.pick(7) as u32;
        let mut src = Vec::new();
        let mut want = Vec::new();
        for _ in 0..r.pick(12) {
            let (entity, bits, frame) = (r.next(), r.next(), r.next());
            src.extend([entity, bits, frame]);
            let selected = match body {
                2 => bits & 1 != 0,
                3 => bits & 2 != 0,
                4 => bits & 6 == 6,
                5 => bits & 14 == 14,
                _ => false,
            };
            if selected {
                want.extend([entity, if body >= 4 { frame } else { 0 }]);
            }
        }
        let cap = match r.pick(3) {
            0 => want.len(),
            1 => want.len().saturating_sub(1),
            _ => 24,
        };
        let mut dst = [u64::MAX; 24];
        let got = gc::gc_schema_rebuild(body, &src, &mut dst[..cap]).unwrap();
        let expected = if body > 5 || cap < want.len() {
            want.clear();
            u32::MAX
        } else {
            accepted += 1;
            if body == 0 {
                u32::MAX - 1
            } else {
                want.len() as u32 / 2
            }
        };
        assert!(got==expected && dst.starts_with(&want) && dst[want.len()..].iter().all(|&x|x==u64::MAX),
                "rebuild {i} body={body} src={src:?} cap={cap} expected={expected} {want:?} got={got} {dst:?}");
    }
    accepted
}

fn read_arg<T: Data>(src: &[u8], bits: fn(T) -> u64) -> Result<u64, DecodeError> {
    let wire = data::Wire::default();
    let mut r = data::Reader::evolving(src, &wire);
    let value = T::decode(&mut r)?;
    r.finish()?;
    Ok(bits(value))
}

// Each input checks an evolving Reader including finish and full error
// text, then a separate successful Rust value with a varied output span.
fn arguments(r: &mut Stream) {
    for (tag, name, width) in [
        (0, "args_unit", 0),
        (1, "args_bool", 1),
        (2, "args_u32", 4),
        (3, "args_u64", 8),
        (4, "args_f32", 4),
        (5, "args_f64", 8),
    ] {
        let mut accepted = 0;
        for i in 0..CASES {
            let raw = match i {
                0 => 0,
                1 => 1,
                2 => u64::MAX,
                3 => 0x80000000,
                4 => 0x8000000000000000,
                5 => 0x7ff000007fa00001,
                6 => 0x7ff800007fc00000,
                7 => 0x7ff000007f800000,
                _ => r.next(),
            };
            let mut input = [0u8; 17];
            input[..8].copy_from_slice(&raw.to_le_bytes());
            input[8..16].copy_from_slice(&r.next().to_le_bytes());
            let mut n = if i < 8 || r.pick(3) == 0 {
                width
            } else {
                r.pick(input.len() + 1)
            };
            if tag == 1 {
                if i < 256 {
                    input[0] = i as u8;
                    n = 1;
                } else if r.pick(2) == 0 {
                    input[0] &= 1;
                }
            }
            let src = &input[..n];
            let result = match tag {
                0 => read_arg::<()>(src, |_| 0),
                1 => read_arg::<bool>(src, u64::from),
                2 => read_arg::<u32>(src, u64::from),
                3 => read_arg::<u64>(src, |x| x),
                4 => read_arg::<f32>(src, |x| u64::from(x.to_bits())),
                _ => read_arg::<f64>(src, f64::to_bits),
            };
            let mut reason = [0xee; 64];
            let got = gc::gc_schema_decode_args(tag, src, &mut reason).unwrap();
            let valid = match &result {
                Ok(bits) => {
                    accepted += 1;
                    let same = match tag {
                        4 if f32::from_bits(*bits as u32).is_nan() => {
                            f32::from_bits(got.bits as u32).is_nan()
                        }
                        5 if f64::from_bits(*bits).is_nan() => f64::from_bits(got.bits).is_nan(),
                        _ => got.bits == *bits,
                    };
                    same && got.code == 0 && got.at == 0 && got.why == 0 && got.written == 0
                }
                Err(error) => {
                    let (code, at, why) = match error {
                        DecodeError::End { at } => (1, *at, 0),
                        DecodeError::Invalid { at, what: "a bool" } => (2, *at, 1),
                        DecodeError::Invalid {
                            at,
                            what: "the end of the value",
                        } => (2, *at, 5),
                        _ => panic!("{name} {i} {src:?} {error}"),
                    };
                    let msg = error.to_string();
                    got.bits == 0
                        && got.code == code
                        && got.at as usize == at
                        && got.why == why
                        && got.written as usize == msg.len()
                        && reason.starts_with(msg.as_bytes())
                }
            };
            assert!(
                valid && reason[got.written as usize..].iter().all(|&b| b == 0xee),
                "{name} decode {i} {src:?} expected {result:?} got {got:?} {reason:?}"
            );
            let (bits, bytes) = match tag {
                0 => (0, data::encode(&())),
                1 => (raw & 1, data::encode(&(raw & 1 != 0))),
                2 => (raw & 0xffffffff, data::encode(&(raw as u32))),
                3 => (raw, data::encode(&raw)),
                4 => (raw & 0xffffffff, data::encode(&f32::from_bits(raw as u32))),
                _ => (raw, data::encode(&f64::from_bits(raw))),
            };
            let cap = match i % 4 {
                0 => width,
                1 => width.saturating_sub(1),
                2 => r.pick(10),
                _ => 9,
            };
            let mut dst = [0xee; 9];
            let got = gc::gc_schema_encode_args(tag, bits, &mut dst[..cap]).unwrap();
            let mut want = [0xee; 9];
            let expected = if cap >= bytes.len() {
                want[..bytes.len()].copy_from_slice(&bytes);
                bytes.len() as u32
            } else {
                u32::MAX
            };
            assert!(got==expected && dst==want,"{name} encode {i} bits={bits} cap={cap} expected={expected} {want:?} got={got} {dst:?}");
        }
        count(name, accepted);
    }
}

// Cross-check a second population of standalone decodes against the
// stock API. Every type sees the same fixed short inputs, followed by
// length, tag and arbitrary-byte damage on freshly encoded values.
fn edges(r: &mut Stream) {
    fn compare<T: Data>(name: &str, r: &mut Stream, make: fn(&mut Stream) -> T) {
        let plan = Plan::new(T::shape(), 0, 0);
        let mut yes = 0;
        let mut total = 0;
        for src in [
            &[][..],
            &[0],
            &[1],
            &[2],
            &[255],
            &[0, 0],
            &[0; 4],
            &[255; 4],
            &[1, 0, 0, 0, 255],
            &[0; 8],
            &[1, 1, 1],
            &[0xc0, 0x80],
            &[1, 0, 0, 0, 2],
        ] {
            yes += u32::from(plan.check(total, 1, src, false, decode::<T>(src)));
            total += 1;
        }
        for i in 0..140_000 {
            let mut src = data::encode(&make(r));
            corrupt(r, i, &mut src);
            if i % 29 == 0 {
                src.insert(0, i as u8);
            }
            yes += u32::from(plan.check(total, 1, &src, false, decode::<T>(&src)));
            total += 1;
        }
        println!("edge_{name} {yes} {}", total - yes);
    }
    compare("bool", r, |r| r.pick(2) != 0);
    compare("u8", r, |r| r.next() as u8);
    compare("i16", r, |r| r.next() as i16);
    compare("u32", r, |r| r.next() as u32);
    compare("u64", r, Stream::next);
    compare("f32", r, |r| f32::from_bits(r.next() as u32));
    compare("f64", r, |r| f64::from_bits(r.next()));
    compare("option", r, |r| {
        (r.pick(2) != 0).then(|| [r.next() as u8, r.next() as u8])
    });
    compare("list", r, |r| {
        (0..r.pick(6))
            .map(|_| (r.pick(2) != 0).then(|| r.next() as u16))
            .collect::<Vec<_>>()
    });
    compare("enum", r, |r| match r.pick(3) {
        0 => Choice::Empty,
        1 => Choice::Value(r.next() as u16),
        _ => Choice::Nested((r.pick(2) != 0).then(|| [r.next() as u8, 0])),
    });
}

fn selections(r: &mut Stream) {
    let (mut saved, mut supplied) = (0, 0);
    for i in 0..CASES {
        let mut rows = Vec::new();
        let mut cols = Vec::new();
        let mut init = Vec::new();
        for list in 0..r.pick(7) {
            rows.extend([if list % 2 == 0 { 0 } else { 7 }, r.next(), 0, 0]);
            for _ in 0..r.pick(5) {
                let id = r.pick(6) as u64;
                let tag = 1 + r.pick(2) as u64;
                rows.extend([tag, id, 0, 0]);
                cols.push((tag, id));
            }
            for _ in 0..r.pick(6) {
                let supplied = r.pick(2) != 0;
                init.push(supplied);
                rows.extend([3, r.next(), 0, 0]);
            }
        }
        let id = r.pick(6) as u64;
        let want = cols
            .iter()
            .position(|v| *v == (1, id))
            .map_or(u32::MAX, |x| x as u32);
        assert_eq!(
            gc::gc_registration_saved_slot(&rows, id),
            Ok(want),
            "case {i} rows={rows:?} id={id}"
        );
        saved += u32::from(want != u32::MAX);
        let start = if i % 113 == 0 {
            u32::MAX
        } else {
            r.pick(init.len() + 1) as u32
        };
        let want = init
            .iter()
            .enumerate()
            .skip(start as usize)
            .find(|(_, v)| **v)
            .map_or(u32::MAX, |(j, _)| j as u32);
        let wire: Vec<_> = init
            .iter()
            .map(|x| [if *x { 12u64 } else { 10 }, r.next(), 0, 0])
            .flatten()
            .collect();
        assert_eq!(
            gc::gc_registration_supplied_ids(&wire, start),
            Ok(want),
            "case {i} init={init:?} start={start}"
        );
        supplied += u32::from(want != u32::MAX);
    }
    count("saved", saved);
    count("supplied", supplied);
}

fn digests(r: &mut Stream) {
    let mut total = 0;
    for i in 0..CASES {
        let n = if i < 3 {
            65535 + i as usize
        } else {
            r.pick(81)
        };
        let bytes: Vec<_> = (0..n).map(|_| r.next() as u8).collect();
        let mut h = data::Hasher::new();
        h.bytes(&bytes);
        let cut = if i < 3 { 65536.min(n) } else { r.pick(n + 1) };
        let mut state = [0; 6];
        let first =
            gc::gc_engine_resource_chunk(&bytes[..cut], n as u64, true, cut == n, &mut state)
                .unwrap();
        let got = if cut == n {
            first
        } else {
            assert_eq!(first, 0);
            gc::gc_engine_resource_chunk(&bytes[cut..], n as u64, false, true, &mut state).unwrap()
        };
        assert_eq!(got, h.finish(), "digest {i} bytes={bytes:?} split={cut}");
        total += 1;
    }
    println!("digest {total} 0");
}

// Construct consistent recent masks from the actual row stamps. The
// reference always checks every row independent of the sparse shortcut.
fn windows(r: &mut Stream) -> u32 {
    let mut positive = 0;
    for i in 0..CASES {
        let since = (r.pick(17) + 1) as u64;
        let mut sides = [[0; 8]; 2];
        let mut stamps = [[0; 64]; 2];
        let mut changed = 0u64;
        let mut pages = 0;
        let mut probes = 0;
        let first = i % 3 == 0;
        let excess = i % 11 == 0;
        let every = i % 23 == 0;
        for (m, side) in sides.iter_mut().zip(stamps.iter_mut()) {
            m[2] = if r.pick(20) == 0 { 14 } else { 0 };
            m[3] = 11;
            m[4] = 6;
            m[7] = r.next();
            let n = r.pick(65);
            for _ in 0..n {
                side[r.pick(64)] = r.next() % 17;
            }
            m[1] = m[2].max(*side.iter().max().unwrap());
            m[0] = m[1].max(r.next() % 17);
            for (j, &stamp) in side.iter().enumerate() {
                if stamp > 11 {
                    m[5] |= 1 << j;
                } else if stamp > 6 {
                    m[6] |= 1 << j;
                }
                if m[2].max(stamp) > since {
                    changed |= 1 << j;
                }
            }
            if first && m[0] > since {
                pages += 1 + u64::from(excess);
            }
            if m[1] > since && m[2] <= since {
                let n = side
                    .iter()
                    .filter(|&&s| s > 11 || (since < 11 && s > 6))
                    .count();
                probes += if n > 16 || every || since < 6 {
                    64
                } else {
                    n as u64
                };
            }
        }
        let mut order = [0u8; 64];
        let got = gc::gc_engine_window(
            &sides[0], &sides[1], &stamps[0], &stamps[1], since, first, excess, every, &mut order,
        )
        .unwrap();
        assert_eq!(
            (got.changed, got.present, got.pages, got.probes),
            (
                changed,
                changed & (sides[0][7] | sides[1][7]),
                pages,
                probes
            ),
            "case {i}"
        );
        assert!(order[..got.count as usize].iter().copied().eq(
            (0..64u8).filter(|&j| changed & (1u64 << j) != 0)), "case {i} {sides:?} {stamps:?}");
        positive += u32::from(changed != 0);
    }
    positive
}

#![allow(dead_code, unused_imports)]
extern crate exact_collection_host as stock;
#[cfg(ch_calls)]
include!("calls.rs");
mod schema {
    include!(env!("SCHEMA"));
}
mod original {
    include!(env!("SOURCE"));
    pub fn custom(
        schema: &exact_collection_api::Descriptor<'_>,
        bytes: &[u8],
    ) -> crate::queue::Applied<Answer> {
        Source::open(crate::store())
            .unwrap()
            .apply_with_schema(schema, 17, bytes, false, &mut false)
    }
}
mod original_view {
    include!(env!("VIEW"));
}
mod k {
    include!(env!("K_SOURCE"));
}
#[path = "adapter/queue.rs"]
mod queue;
mod source {
    include!("adapter/source.rs");
    pub fn custom(
        schema: &exact_collection_api::Descriptor<'_>,
        bytes: &[u8],
    ) -> crate::queue::Applied<Answer> {
        Source::open(crate::store())
            .unwrap()
            .apply_with_schema(schema, 17, bytes, false, &mut false)
    }
}
#[path = "adapter/view.rs"]
mod view;
use exact_collection_api::*;
use exact_store_api::StoreDirectory;
use exact_store_memory::{Directories, Memory};
use queue::Applied;

impl original::SourceStore for Memory {
    fn take_commit(&self) -> original::Commit {
        original::Commit::None
    }
}
impl source::SourceStore for Memory {
    fn take_commit(&self) -> source::Commit {
        source::Commit::None
    }
}
fn store() -> Memory {
    Directories::default().open("q".as_ref(), 1).unwrap()
}

fn next(x: &mut u64) -> u64 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    *x
}

fn frame<T: Record>(v: T, b: &mut Vec<u8>) {
    b.extend([1, T::TAG]);
    v.write(b).unwrap();
}

fn generate(op: u8, i: u32, rng: &mut u64, b: &mut Vec<u8>) {
    b.clear();
    let x = next(rng);
    let id = if x & 7 == 0 { x as u32 } else { 1 };
    let number = if x & 3 == 0 { x } else { 1 };
    let key = || {
        vec![match (x >> 8) & 15 {
            0 => Value::Null,
            1 => Value::Text(format!("\0{}\n\u{10ffff}", x)),
            2 => Value::Boolean(x & 8 == 0),
            3 => Value::Signed(x as i64),
            4 => Value::Bytes(x.to_be_bytes().to_vec()),
            5 => Value::Number(f64::from_bits(x & 0xffefffffffffffff)),
            _ => Value::Unsigned(number),
        }]
    };
    let position = || Position {
        order: key(),
        key: key(),
    };
    let cut = || match (x >> 12) & 7 {
        1 => Cut::Before(position()),
        2 => Cut::After(position()),
        3 => Cut::High,
        _ => Cut::Low,
    };
    let prefix = || if x & 16 == 0 { vec![] } else { key() };
    let span = || Span {
        prefix: prefix(),
        lo: cut(),
        hi: Cut::High,
    };
    let ticket = || Ticket {
        grant: 17,
        source: 1,
        collection: id,
        span: span(),
        captured_seq: x & 1,
        nonce: number,
    };
    if matches!(op, 0 | 1 | 4 | 5) {
        id.write(b).unwrap();
    }
    if (8..=12).contains(&op) {
        number.write(b).unwrap();
    }
    match op {
        0 | 9 | 11 => (),
        1 => key().write(b).unwrap(),
        2 => {
            let mut fields = key();
            fields.push(Value::Bytes(x.to_le_bytes().to_vec()));
            let row = Row {
                shape: 1,
                version: 1,
                fields,
            };
            let edit = match (x >> 16) & 7 {
                1 => DeltaEdit::Remove(key()),
                2 => DeltaEdit::Replace(Page {
                    ticket: ticket(),
                    served_position: None,
                    rows: vec![row],
                }),
                3 => DeltaEdit::Mark(Mark {
                    span: span(),
                    coverage: Coverage::Loaded,
                }),
                _ => DeltaEdit::Put(row),
            };
            let state = if x & 32 == 0 {
                SourceState::Keep
            } else {
                SourceState::Advance(Advance {
                    expected: vec![],
                    next: x.to_le_bytes().to_vec(),
                })
            };
            let deltas = if x & 64 == 0 {
                vec![]
            } else {
                vec![Delta {
                    collection: id,
                    edit,
                }]
            };
            frame(
                Batch {
                    source: 1,
                    seq: number,
                    state,
                    durability: Durability::Strict,
                    deltas,
                },
                b,
            )
        }
        4 => {
            prefix().write(b).unwrap();
            cut().write(b).unwrap();
            (x & 2 == 0).write(b).unwrap();
        }
        5 => span().write(b).unwrap(),
        6 => frame(ticket(), b),
        7 | 8 | 12 => {
            let anchor = match (x >> 16) & 7 {
                1 => Anchor::End,
                2 => Anchor::At(Located {
                    identity: Identity {
                        collection: id,
                        key: key(),
                    },
                    position: position(),
                }),
                _ => Anchor::Start,
            };
            frame(
                Demand {
                    collection: id,
                    prefix: prefix(),
                    anchor,
                    before: (x & 3) as u32,
                    after: 2,
                    velocity_rows_per_second: f64::from_bits(x & 0xffefffffffffffff),
                },
                b,
            )
        }
        10 => number.write(b).unwrap(),
        _ => unreachable!(),
    }
    let n = next(rng) as usize;
    let pos = n % b.len();
    match i % 16 {
        0 => b.clear(),
        1 => b.truncate(pos),
        2 => b.push(x as u8),
        3 => b[pos] ^= 1 << (x % 8),
        4 => b[pos] = (i / 16) as u8,
        5 => b[0] = (i / 16) as u8,
        6 => b[1] = (i / 16) as u8,
        7 => b[pos..].fill(255),
        8 => b[pos..].fill(0),
        9 => b.extend([0xf0, 0x80, 0x80, 0xff]),
        10 => {
            b.clear();
            for _ in 0..n % 64 {
                b.push(next(rng) as u8);
            }
        }
        11 if op == 1 => {
            b.truncate(4);
            b.extend([0, 0, 0, 1, 5, 0, 0, 0, 1, x as u8]);
        }
        _ => (),
    }
}

fn applied(a: Applied<source::Answer>) -> (u8, Option<source::Answer>, Option<usize>) {
    match a {
        Applied::Deferred => (0, None, None),
        Applied::Busy(r) => (1, Some(r), None),
        Applied::Answer { reply, packet } => (2, Some(reply), packet),
    }
}

fn lifecycle() {
    let mut rust = original::Source::open(store()).unwrap();
    let mut port = source::Source::open(store()).unwrap();
    let mut a = original_view::ViewPort::default();
    let mut b = view::ViewPort::default();
    let mut d = Vec::new();
    frame(
        Demand {
            collection: 1,
            prefix: vec![],
            anchor: Anchor::Start,
            before: 1,
            after: 2,
            velocity_rows_per_second: 0.0,
        },
        &mut d,
    );
    for grant in [17, 18] {
        let old = a.read(rust.engine(), grant, 7, &d);
        assert!(old.is_ok());
        assert_eq!(old, b.read(port.engine(), grant, 7, &d));
        assert_eq!(a.lease(), b.lease());
        rust.end_grant(grant);
        port.end_grant(grant);
    }
    assert_eq!(rust.reclaim(), port.reclaim());
    let batch = exact_store_api::Batch::default();
    let p = original::batch_price(&batch, &std::cell::Cell::default()).unwrap();
    let q = source::batch_price(&batch, &std::cell::Cell::default()).unwrap();
    assert_eq!((p.record, p.packet), (q.record, q.packet));
}

fn direct_reads(compare: bool) {
    let mut rust = original::Source::open(store()).unwrap();
    let mut port = source::Source::open(store()).unwrap();
    let mut a = original_view::ViewPort::default();
    let mut b = view::ViewPort::default();
    let (coverage, begin, batch) = requests();
    let ticket = rust.begin_page(17, &begin).unwrap();
    let mut failed = 0;
    for (op, data) in [
        (4, vec![]),
        (4, coverage),
        (5, vec![]),
        (5, begin),
        (6, ticket),
        (2, batch),
        (15, vec![]),
        (15, vec![0; 8]),
    ] {
        let view = op == 15;
        let err = if view {
            a.read(rust.engine(), 1, op, &data).unwrap_err()
        } else {
            rust.read(op, &data).unwrap_err()
        };
        println!("[{view},{op},{data:?},{err:?}]");
        if compare {
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if view {
                    b.read(port.engine(), 1, op, &data).err()
                } else {
                    port.read(op, &data).err()
                }
            }));
            if got.as_ref().ok() != Some(&Some(err)) {
                eprintln!("direct {op} {data:?}: expected {err:?}, got {got:?}");
                failed += 1;
            }
        }
    }
    assert_eq!(failed, 0, "direct read mismatches");
}

fn descriptor_case() {
    let c = &schema::SCHEMA.collections[0];
    let collections = [Collection {
        id: c.id,
        holding: Holding::Windowed,
        shape: c.shape,
        version: c.version,
        fields: &c.fields[..1],
        primary: c.primary,
        order: c.order,
        prefix_len: 0,
    }];
    let schema = Descriptor {
        collections: &collections,
        sources: schema::SCHEMA.sources,
    };
    schema.validate().unwrap();
    let mut bytes = Vec::new();
    frame(
        Batch {
            source: 1,
            seq: 1,
            state: SourceState::Keep,
            durability: Durability::Strict,
            deltas: vec![Delta {
                collection: 1,
                edit: DeltaEdit::Remove(vec![Value::Unsigned(1)]),
            }],
        },
        &mut bytes,
    );
    assert_eq!(
        applied(original::custom(&schema, &bytes)),
        applied(source::custom(&schema, &bytes)),
        "one unsigned field"
    );
}

// A correct adapter must expose each wrong K answer in a fault build.
fn probe(stock: bool) {
    let mut demand = Vec::new();
    frame(
        Demand {
            collection: 1,
            prefix: vec![],
            anchor: Anchor::Start,
            before: 1,
            after: 2,
            velocity_rows_per_second: 0.0,
        },
        &mut demand,
    );
    let id = 1u32.to_be_bytes();
    let mut key = id.to_vec();
    vec![Value::Unsigned(1)].write(&mut key).unwrap();
    let (coverage, begin, batch) = requests();
    let ticket = original::Source::open(store())
        .unwrap()
        .begin_page(17, &begin)
        .unwrap();
    macro_rules! read {
        ($src:expr,$view:expr) => {{
            let mut s = $src;
            let mut v = $view;
            for e in [
                s.read(0, &id).err(),
                s.read(1, &key).err(),
                s.read(4, &id).err(),
                v.read(s.engine(), 17, 7, &demand).err(),
                v.read(s.engine(), 17, 15, &[0; 8]).err(),
                s.coverage(&coverage).err(),
                s.begin_page(17, &begin).err(),
                s.cancel_page(17, &ticket).err(),
                applied(s.apply(17, &batch, false, &mut false))
                    .1
                    .unwrap()
                    .err(),
                v.take(s.engine()).err(),
            ] {
                println!("{}", e.unwrap_or("ok"));
            }
        }};
    }
    if stock {
        read!(
            original::Source::open(store()).unwrap(),
            original_view::ViewPort::default()
        );
    } else {
        read!(
            source::Source::open(store()).unwrap(),
            view::ViewPort::default()
        );
    }
}

fn requests() -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let mut coverage = 1u32.to_be_bytes().to_vec();
    Vec::<Value>::new().write(&mut coverage).unwrap();
    Cut::Low.write(&mut coverage).unwrap();
    true.write(&mut coverage).unwrap();
    let mut begin = 1u32.to_be_bytes().to_vec();
    Span {
        prefix: vec![],
        lo: Cut::Low,
        hi: Cut::High,
    }
    .write(&mut begin)
    .unwrap();
    let batch = encode(
        &schema::SCHEMA,
        &Batch {
            source: 1,
            seq: 1,
            state: SourceState::Keep,
            durability: Durability::Strict,
            deltas: vec![],
        },
    )
    .unwrap();
    (coverage, begin, batch)
}

fn replacement(keys: impl IntoIterator<Item = u64>, case: u32) -> Batch {
    let rows = keys
        .into_iter()
        .map(|n| Row {
            shape: if case == 5 { 2 } else { 1 },
            version: 1,
            fields: vec![Value::Unsigned(n), Value::Bytes(vec![])],
        })
        .collect();
    let at = || Position {
        order: vec![Value::Unsigned(3)],
        key: vec![Value::Unsigned(3)],
    };
    let span = Span {
        prefix: vec![],
        lo: if case == 1 {
            Cut::Before(at())
        } else {
            Cut::Low
        },
        hi: if case == 2 {
            Cut::Before(at())
        } else if case == 6 {
            Cut::After(at())
        } else {
            Cut::High
        },
    };
    let ticket = Ticket {
        grant: 17,
        source: if case == 3 { 2 } else { 1 },
        collection: if case == 4 { 2 } else { 1 },
        span,
        captured_seq: 0,
        nonce: 1,
    };
    Batch {
        source: 1,
        seq: 1,
        state: SourceState::Keep,
        durability: Durability::Strict,
        deltas: vec![Delta {
            collection: 1,
            edit: DeltaEdit::Replace(Page {
                ticket,
                served_position: None,
                rows,
            }),
        }],
    }
}

fn page_vectors() {
    for (keys, case) in [
        (vec![], 0),
        (vec![3, 1, 6, 2, 4, 5], 0),
        (vec![5, 4, 7, 3, 5], 0),
        (vec![1, 1], 0),
        (vec![1, 3, 1], 0),
        (vec![3, 4], 1),
        (vec![2, 3], 1),
        (vec![1, 2], 2),
        (vec![2, 3], 2),
        (vec![1], 3),
        (vec![1], 4),
        (vec![1], 5),
        (vec![3], 2),
        (vec![3], 6),
        (vec![4], 6),
    ] {
        let batch = replacement(keys, case);
        let valid = batch.validate(&schema::SCHEMA).is_ok();
        let mut data = Vec::new();
        frame(batch, &mut data);
        println!("[{valid},{data:?}]");
    }
}

fn large_inputs() {
    let rust = original::Source::open(store()).unwrap();
    let port = source::Source::open(store()).unwrap();
    let mut lookup = 1u32.to_be_bytes().to_vec();
    vec![Value::Bytes(vec![42; 32768])]
        .write(&mut lookup)
        .unwrap();
    assert_eq!(rust.read(1, &lookup), port.read(1, &lookup));
    println!("lookup {}", lookup.len());
    for n in [250u64, 500, 1000, 2000, 4000] {
        let mut bytes = Vec::new();
        frame(replacement((1..=n).rev(), 0), &mut bytes);
        let start = std::time::Instant::now();
        let r = applied(original::custom(&schema::SCHEMA, &bytes));
        let rt = start.elapsed();
        let start = std::time::Instant::now();
        let p = applied(source::custom(&schema::SCHEMA, &bytes));
        let pt = start.elapsed();
        assert_eq!(r, p);
        assert!(matches!(p.1, Some(Ok(_))));
        println!("rows {n} rust {rt:?} adapter {pt:?}");
    }
}

// The typed writer normalizes zero and refuses nonfinite values.
// Inject raw bits after framing so the actual readers see every case.
fn float_cases() {
    let mut count = 0;
    for bits in [
        0u64, 1 << 63, 1, 0x7ff0000000000000, 0xfff0000000000000, 0x7ff8000000000001,
    ] {
        let mut rust = original::Source::open(store()).unwrap();
        let mut port = source::Source::open(store()).unwrap();
        let mut key = Vec::new();
        1u32.write(&mut key).unwrap();
        vec![Value::Number(0.0)].write(&mut key).unwrap();
        let offset = key.len() - 8;
        key[offset..].copy_from_slice(&bits.to_be_bytes());
        assert_eq!(rust.read(1, &key), port.read(1, &key), "lookup {bits:x}");
        count += 1;
        for op in [7, 8, 12] {
            let mut a = original_view::ViewPort::default();
            let mut b = view::ViewPort::default();
            let mut input = Vec::new();
            if op != 7 {
                1u64.write(&mut input).unwrap();
            }
            frame(Demand {
                collection: 1,
                prefix: vec![],
                anchor: Anchor::Start,
                before: 1,
                after: 2,
                velocity_rows_per_second: 0.0,
            }, &mut input);
            let offset = input.len() - 8;
            input[offset..].copy_from_slice(&bits.to_be_bytes());
            assert_eq!(a.read(rust.engine(), 17, op, &input),
                       b.read(port.engine(), 17, op, &input), "view {op} {bits:x}");
            assert_eq!(a.lease(), b.lease());
            count += 1;
        }
    }
    println!("{count}");
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        #[cfg(ch_calls)]
        Some("--calls") => return calls(),
        #[cfg(ch_calls)]
        Some("--effects") => return effects(),
        Some("--float") => return float_cases(),
        Some("--read-vectors") => return direct_reads(false),
        Some("--pages") => return page_vectors(),
        Some("--large") => return large_inputs(),
        Some("--probe") => return probe(false),
        Some("--stock-probe") => return probe(true),
        Some("--direct") => return direct_reads(true),
        _ => (),
    }
    descriptor_case();
    lifecycle();
    let rounds: u32 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut rng: u64 = 0x5ca1ab1e_519d1ff0;
    let mut bytes = Vec::new();
    let mut counts = [0u32; 15];
    let mut rust = original::Source::open(store()).unwrap();
    let mut port = source::Source::open(store()).unwrap();
    let mut a = original_view::ViewPort::default();
    let mut b = view::ViewPort::default();
    for i in 0..rounds {
        if i % 1024 == 1023 {
            rust = original::Source::open(store()).unwrap();
            port = source::Source::open(store()).unwrap();
            a = original_view::ViewPort::default();
            b = view::ViewPort::default();
        }
        // Vary length independently of opcode, before polling the lease.
        let op = 2 + (i % 254) as u8;
        let v = (i % 250) as u8;
        let v = if v < 7 { v } else { v + 6 };
        let words = rng.to_be_bytes();
        let data = &words[..((i / 254) % 9) as usize];
        assert_eq!(
            rust.read(op, data),
            port.read(op, data),
            "unknown source {op} at {i}"
        );
        counts[13] += 1;
        let data = &words[..((i / 250) % 9) as usize];
        let lease = a.lease();
        assert_eq!(
            a.read(rust.engine(), 17, v, data),
            b.read(port.engine(), 17, v, data),
            "unknown view {v} at {i}"
        );
        assert_eq!((a.lease(), b.lease()), (lease, lease));
        counts[14] += 1;
        for op in [0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12] {
            generate(op, i, &mut rng, &mut bytes);
            let d = &bytes[..];
            macro_rules! compare {
                ($x:expr,$y:expr) => {
                    assert_eq!($x, $y, "round {i} op {op} input {d:?}")
                };
            }
            match op {
                0 | 1 => compare!(rust.read(op, d), port.read(op, d)),
                2 => {
                    let (mut l, mut r) = (false, false);
                    compare!(
                        applied(rust.apply(17, d, i & 1 == 0, &mut l)),
                        applied(port.apply(17, d, i & 1 == 0, &mut r))
                    );
                    compare!(l, r);
                }
                4 => compare!(rust.coverage(d), port.coverage(d)),
                5 => compare!(rust.begin_page(17, d), port.begin_page(17, d)),
                6 => compare!(rust.cancel_page(17, d), port.cancel_page(17, d)),
                _ => {
                    compare!(
                        a.read(rust.engine(), 17, op, d),
                        b.read(port.engine(), 17, op, d)
                    );
                    compare!(a.lease(), b.lease());
                }
            }
            counts[op as usize] += 1;
        }
        assert_eq!(
            a.take(rust.engine()),
            b.take(port.engine()),
            "take at round {i}"
        );
    }
    println!("{counts:?}");
}

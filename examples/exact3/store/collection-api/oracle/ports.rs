include!(concat!(env!("S"), "/ports.rs"));
use super::{ffi, rng};
use std::cell::Cell;
thread_local! { static CASES:Cell<usize>=const{Cell::new(0)}; }

fn code(e: Invalid) -> u64 {
    e as u64 + 1
}

fn compare<T: Record>(bytes: &[u8]) {
    let mut h = vec![0; bytes.len() * 6 + 128];
    let mut dst = vec![0; bytes.len()];
    let k = ffi::ca_roundtrip(bytes, T::TAG as u32, &mut h, &mut dst).unwrap();
    match exact_collection_api::decode_structure::<T>(bytes) {
        Ok(v) => {
            let mut raw = vec![1, T::TAG];
            v.write(&mut raw).unwrap();
            assert_eq!(k, (raw.len() as u64) << 32, "tag={} {bytes:?}", T::TAG);
            assert_eq!(dst, raw);
        }
        Err(e) => assert_eq!(k, code(e), "tag={} {bytes:?}", T::TAG),
    }
    CASES.set(CASES.get() + 1);
}

fn sweep<T: Record>(_schema: &Descriptor, bytes: &[u8]) {
    SEEDS.with_borrow_mut(|seeds| seeds[T::TAG as usize].push(bytes.to_vec()));
    for n in 0..=bytes.len() {
        compare::<T>(&bytes[..n]);
    }
    compare::<T>(&[bytes, &[0]].concat());
    let mut seed = 0x9e3779b97f4a7c15;
    for _ in 0..64 {
        let mut b = bytes.to_vec();
        let i = rng(&mut seed) as usize % b.len();
        b[i] ^= rng(&mut seed) as u8;
        compare::<T>(&b);
    }
}

pub fn run() {
    cases();
    let r = Receipt {
        grant: 1,
        lease: 2,
        generation: 4,
        base: 0,
        next: 1,
        head: 1,
        collection: 9,
        prefix: vec![Value::Boolean(true)],
        anchor: None,
        low: Edge {
            state: EdgeState::End,
            cut: Cut::Low,
        },
        high: Edge {
            state: EdgeState::Hole,
            cut: Cut::High,
        },
        changes: Changes::Reset(vec![]),
    };
    packet(&r);
    let row = row(1, "body", 4);
    let position = COLLECTION.position(&row).unwrap();
    let identity = Identity {
        collection: 9,
        key: position.key.clone(),
    };
    let at = Located {
        identity: identity.clone(),
        position,
    };
    let presented = Presented {
        at: at.clone(),
        row: row.clone(),
    };
    packet(&Receipt {
        anchor: Some(at.clone()),
        changes: Changes::Edit(vec![
            Edit::Insert(Insert {
                index: 1,
                row: presented.clone(),
            }),
            Edit::Delete(Delete { index: 2, identity }),
            Edit::Move(Move { from: 2, to: 1, at }),
            Edit::Update(Update {
                index: 0,
                row: presented,
            }),
        ]),
        ..r
    });
    packet(&Delta {
        collection: 9,
        edit: DeltaEdit::Put(row),
    });
    packet(&Delta {
        collection: 9,
        edit: DeltaEdit::Mark(Mark {
            span: Span {
                prefix: vec![Value::Boolean(true)],
                lo: Cut::Low,
                hi: Cut::High,
            },
            coverage: Coverage::Loaded,
        }),
    });
    packet(&Resume {
        head: 29,
        tokens: vec![0, 255],
        durable: true,
    });
    println!("{} structural packets", CASES.get());
    generated::<Batch>();
    generated::<Delta>();
    generated::<Ticket>();
    generated::<Anchor>();
    generated::<Demand>();
    generated::<Ack>();
    generated::<Refusal>();
    generated::<Receipt>();
    generated::<Resume>();
    generated::<ApplyReply>();
}

include!("spec.rs");
thread_local! {
    static SEEDS: std::cell::RefCell<Vec<Vec<Vec<u8>>>> = std::cell::RefCell::new(vec![vec![]; 11]);
}

// Compose from all valid nested fixtures for each tag. Exercise both entry
// points independently, including framing errors before schema validation.
fn generated<T: Record>() {
    let tag = T::TAG as u32;
    let mut seed = 0x5ba7dd6ace415cd3 ^ u64::from(tag);
    let inputs = SEEDS.with_borrow(|seeds| seeds[tag as usize].clone());
    assert!(!inputs.is_empty(), "no seeds for {tag}");
    let schema: Vec<_> = spec(&SCHEMA)[4..]
        .chunks_exact(4)
        .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
        .collect();
    let mut h = vec![0; 8192];
    let mut dst = Vec::new();
    let mut bytes = Vec::new();
    let mut ok = [0usize; 2];
    let mut count = 0;
    for i in 0..1_000_000 {
        let sample = &inputs[rng(&mut seed) as usize % inputs.len()];
        bytes.clear();
        bytes.extend(sample);
        let at = 2 + rng(&mut seed) as usize % (sample.len() - 2);
        let b = rng(&mut seed) as u8;
        let end = (at + 4).min(bytes.len());
        match i % 16 {
            0 => bytes[1] = (i / 16) as u8,
            1 => bytes.truncate(rng(&mut seed) as usize % (sample.len() + 1)),
            2 => bytes[at..end].fill(0xff),
            3 => bytes[at..end].fill(0),
            4 => bytes.extend([b, 0]),
            5 => bytes[at] = b % 8,
            6 => {
                bytes.splice(at..end, [0xed, 0xa0, 0x80, 0xff]);
            }
            7 => bytes[at] = b % 32,
            8 => {
                bytes.splice(at..at, sample[2..at].iter().copied());
            }
            9 => bytes[0] = b,
            10 => bytes[2] = (i / 16) as u8,
            11 => bytes[at..end].copy_from_slice(&rng(&mut seed).to_be_bytes()[..end - at]),
            12 => bytes[at] ^= 1 << (b % 8),
            13 => bytes[at] = b,
            14 => {
                bytes.drain(at..end);
            }
            _ => {}
        }
        dst.resize(bytes.len(), 0);
        h.resize(h.len().max(512 + bytes.len() * 8), 0);
        for checked in [false, true] {
            let rust = if checked {
                decode::<T>(&SCHEMA, &bytes).and_then(|v| encode(&SCHEMA, &v))
            } else {
                decode_structure::<T>(&bytes).map(|v| {
                    let mut raw = vec![1, T::TAG];
                    v.write(&mut raw).unwrap();
                    raw
                })
            };
            dst.fill(0xcc);
            let result = if checked {
                ffi::ca_checked(&schema, &bytes, tag, &mut h, &mut dst)
            } else {
                ffi::ca_roundtrip(&bytes, tag, &mut h, &mut dst)
            };
            let k = result.unwrap_or_else(|e| panic!("case {i} {tag} {checked} {bytes:?}: {e:?}"));
            match rust {
                Err(e) => assert_eq!(k, code(e), "case {i} {tag} {checked} {bytes:?}"),
                Ok(raw) => {
                    assert_eq!(
                        k,
                        (raw.len() as u64) << 32,
                        "case {i} {tag} {checked} {bytes:?}"
                    );
                    assert_eq!(dst, raw, "case {i} {tag} {checked} {bytes:?}");
                    ok[checked as usize] += 1;
                }
            }
        }
        count += 1;
    }
    assert!(ok.iter().all(|&n| n > 0 && n < count));
    println!(
        "{count} generated packets tag {tag} accepted {} {}",
        ok[0], ok[1]
    );
}

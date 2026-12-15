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
}

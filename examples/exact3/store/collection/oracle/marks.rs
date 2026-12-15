use crate::{
    fixture::*,
    jobs::{Job, Jobs},
    original::{family_key, read_head},
    points::Writes,
    positions::catalog,
    spans::Spans,
    store_refusal, vector, SpanKeys,
};
use exact_collection_api::{
    ordered::{Map, Set},
    Collection, CollectionId, Coverage, Cut, Position, Refusal, Span, Value, ORDER_KEY_OVERHEAD,
};
use exact_store_api::{Batch, Bound, Durability, Operation, Range, Store, MAX_KEY_BYTES};
use exact_store_memory::Directories;
fn blob(t: &mut Vec<u8>, v: &[u8]) {
    t.push(1 + v.len() as u8);
    t.extend(v)
}
fn push(l: &mut RecordLoan, cut: &Cut) {
    match cut {
        Cut::Low => l.meta.push(0),
        Cut::High => l.meta.push(3),
        Cut::Before(p) | Cut::After(p) => {
            l.meta
                .push(if matches!(cut, Cut::Before(_)) { 1 } else { 2 });
            l.values(&p.order);
            l.values(&p.key)
        }
    }
}
fn base(c: &Collection<'_>, mode: u8, l: RecordLoan) -> Vec<u8> {
    let w = catalog(std::slice::from_ref(c), &[]);
    let mut t = vec![w.len() as u8];
    for v in w {
        t.extend(v.to_be_bytes())
    }
    t.push(l.meta.len() as u8);
    for x in l.meta {
        t.extend(x.to_be_bytes())
    }
    t.push(l.bytes.len() as u8);
    t.extend(l.bytes);
    t.push(mode);
    t
}
pub fn cases() {
    let c = &SCHEMA.collections[0];
    let prefix = all().prefix;
    let a = c.position(&message("a", 1.)).unwrap();
    let b = c.position(&message("b\0", 2.)).unwrap();
    let mut bad = a.clone();
    bad.order.clear();
    let cuts = [
        Cut::Low,
        Cut::Before(a.clone()),
        Cut::After(a.clone()),
        Cut::Before(b.clone()),
        Cut::After(b.clone()),
        Cut::High,
        Cut::Before(bad.clone()),
    ];
    for lo in &cuts {
        for hi in std::iter::once(None).chain(cuts.iter().map(Some)) {
            let mut l = RecordLoan::default();
            l.values(&prefix);
            push(&mut l, lo);
            if let Some(h) = hi {
                push(&mut l, h)
            }
            let mut t = base(c, hi.is_some() as u8, l);
            let actual = match hi {
                Some(h) => SpanKeys::from_cuts(c, &prefix, (lo, h)).map(|s| (s.prefix, s.lo, s.hi)),
                None => {
                    cut_key(c, &prefix, lo).map(|k| (prefix_key(c, &prefix).unwrap(), k, vec![]))
                }
            };
            t.push(actual.is_ok() as u8);
            if let Ok((p, k, end)) = actual {
                blob(&mut t, &p);
                blob(&mut t, &k);
                if hi.is_some() {
                    blob(&mut t, &end)
                }
            }
            vector("span_keys", &[&t])
        }
    }
    for pos in [a, b, bad] {
        let mut l = RecordLoan::default();
        l.values(&pos.order);
        l.values(&pos.key);
        let mut t = base(c, 2, l);
        let result = c.position_key(&pos);
        t.push(result.is_ok() as u8);
        if let Ok(k) = result {
            blob(&mut t, &prefix_key(c, &prefix).unwrap());
            blob(&mut t, &k)
        }
        vector("span_keys", &[&t])
    }
    let id = c.id;
    let head = cut_prefix(id, b"p");
    let key = |cut: u8, ver: u64| versioned(&[head.as_slice(), &[cut]].concat(), ver);
    let cover = |generation| Cover {
        loaded: generation % 2 == 1,
        generation,
    };
    for bits in 0..128u8 {
        let dirs = Directories::default();
        let mut store = crate::origin_fixture::store(&dirs);
        let version = if bits & 64 != 0 { u64::MAX } else { 2 };
        let k = key(4, version);
        let raw = if bits & 2 == 0 {
            cover(3).encode()
        } else {
            vec![2]
        };
        if bits & 1 != 0 {
            store
                .commit(
                    &Batch::new([Operation::Put(k.clone(), raw.clone())]).unwrap(),
                    Durability::Strict,
                )
                .unwrap()
        }
        let mut s = Staged::default();
        if bits & 4 != 0 {
            s.points.insert(key(4, version), cover(6));
        }
        if bits & 8 != 0 {
            s.points.insert(key(3, 1), cover(5));
        }
        let before = bits & 16 != 0;
        let cut = if bits & 32 != 0 { 5 } else { 4 };
        let actual = Query {
            store: &store,
            open: None,
            staged: Some(&s),
        }
        .cover(id, b"p", &[cut], before);
        let mut t = vec![bits, id as u8, cut, head.len() as u8];
        t.extend(&head);
        t.extend(&k);
        t.push(raw.len() as u8);
        t.extend(&raw);
        match actual {
            Ok(v) => t.extend(v.encode()),
            Err(Refusal::DamagedStore) => t.push(9),
            _ => panic!(),
        }
        vector("prior", &[&t])
    }
    for bits in 0..32u8 {
        let dirs = Directories::default();
        let mut store = crate::origin_fixture::store(&dirs);
        let span = SpanKeys {
            prefix: b"p".to_vec(),
            lo: vec![2],
            hi: vec![6],
        };
        let mut staged = Staged::default();
        let mut ops = vec![];
        for i in 2..=6u8 {
            let k = key(i, (i - 1) as u64);
            if bits & 1 != 0 {
                ops.push(Operation::Put(k.clone(), cover(i as u64).encode()))
            }
            if bits & 2 != 0 {
                staged.points.insert(k.clone(), cover(10 + i as u64));
            }
            if bits & 4 != 0 && i == 3 {
                staged.retired.add(k);
            }
        }
        if bits & 8 != 0 {
            staged.jobs.insert(5, Job::new(span.clone(), 0));
        }
        store
            .commit(&Batch::new(ops).unwrap(), Durability::Strict)
            .unwrap();
        let current = if bits & 16 != 0 { 3 } else { 5 };
        let edits = Query {
            store: &store,
            open: None,
            staged: Some(&staged),
        }
        .loaded_edits(&head, &span, current, &mut Writes::new(None))
        .unwrap();
        let mut t = vec![bits, id as u8, current as u8];
        for (k, c) in edits.points {
            t.extend([1, k[head.len()], c.generation as u8, c.loaded as u8]);
        }
        t.push(0);
        for (k, stored) in edits.retired {
            t.extend([k[head.len()], stored as u8]);
        }
        vector("loaded", &[&t])
    }
    for bits in 0..16u8 {
        let dirs = Directories::default();
        let mut store = crate::origin_fixture::store(&dirs);
        let count = if bits & 4 != 0 { u64::MAX } else { 3u64 };
        store
            .commit(
                &Batch::new([Operation::Put(
                    family_key(id, 5, false),
                    count.to_be_bytes().to_vec(),
                )])
                .unwrap(),
                Durability::Strict,
            )
            .unwrap();
        let mut marks = Marks::default();
        let mut t = vec![bits, id as u8];
        t.extend(count.to_be_bytes());
        let mut w = Writes::new(None);
        for j in 0..2 {
            let hole = bits & (1 << j) != 0;
            let mut runs = vec![];
            let s = SpanKeys {
                prefix: b"p".to_vec(),
                lo: vec![2],
                hi: vec![6],
            };
            let r = marks.stage(
                &store,
                &Jobs::new(),
                c,
                s,
                if hole {
                    Coverage::Hole
                } else {
                    Coverage::Loaded
                },
                (bits & 8 != 0).then_some(&mut runs),
                &mut w,
            );
            if r == Err(Refusal::GenerationExhausted) {
                t.push(16);
                break;
            }
            r.unwrap();
            let stage = marks.0.get(&id).unwrap();
            let v = stage.counter.unwrap();
            t.push(0);
            t.extend(v.to_be_bytes());
            t.push(runs.len() as u8);
            t.push(stage.holes.contains(b"p", &[3]) as u8);
            t.extend(stage.points.get(&key(2, v)).unwrap().encode());
            t.extend(stage.points.get(&key(6, v)).unwrap().encode())
        }
        vector("mark_steps", &[&t])
    }
}

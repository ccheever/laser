use crate::{
    fixture::*,
    original::{marker, order_key, primary_key, PrimaryRecord},
    positions::catalog,
    vector,
};
use exact_collection_api::{ordered::Map, *};
mod run {
    pub const BYTE_CAP: usize = 4194304;
}
struct Lease {
    points: Map<Vec<u8>, change::Point>,
    point_bytes: usize,
    demand: Demand,
    selection_prefix: Vec<Value>,
}
mod change {
    use super::*;
    /*record*/
    pub fn test(s: &mut Lease, value: Option<&[u8]>, field: Option<Vec<u8>>) -> (u8, usize, bool) {
        s.record(None, b"k", value, vec![field], false);
        let p = s.points.get(&b"k"[..]).unwrap();
        (
            match p.body {
                Body::Gather => 4,
                Body::Deleted => 1,
                Body::Ready(_, ref f) if f[0].as_deref() == Some(b"old") => 3,
                _ => 2,
            },
            s.point_bytes,
            p.position.is_some(),
        )
    }
}
fn spec(d: &Descriptor<'_>) -> Vec<u8> {
    let w = catalog(d.collections, d.sources);
    let mut t = vec![w.len() as u8];
    for v in w {
        t.extend(v.to_be_bytes())
    }
    t
}
fn blob(t: &mut Vec<u8>, v: &[u8]) {
    t.push(v.len().try_into().unwrap());
    t.extend(v)
}
pub fn cases() {
    let c = &SCHEMA.collections[0];
    let row = message("a", 1.);
    let position = c.position(&row).unwrap();
    let record = PrimaryRecord {
        position: position.clone(),
        identity: Identity {
            collection: c.id,
            key: key("a"),
        },
        generation: 1,
        stamp: 2,
        body: row,
        apart: vec![],
    };
    let data = record.encode(None).unwrap();
    for mode in 0..16u8 {
        for delta in [0, 1, 3, 4, 5, 6, 7] {
            let selection = if mode & 8 == 0 {
                all().prefix
            } else {
                vec![Value::Text("elsewhere".into())]
            };
            let mut s = Lease {
                points: Map::new(),
                point_bytes: run::BYTE_CAP - data.len() - delta,
                demand: demand(Anchor::Start),
                selection_prefix: selection.clone(),
            };
            let prior = mode & 1 != 0;
            if prior {
                s.points.insert(
                    b"k".to_vec(),
                    change::Point {
                        position: None,
                        body: change::Body::Ready(vec![8], vec![Some(b"old".to_vec())]),
                    },
                );
                s.point_bytes += 4
            }
            let value = (mode & 2 != 0).then_some(data.as_slice());
            let field = (mode & 4 != 0).then_some(b"newer".to_vec());
            let mut t = vec![mode];
            t.extend((s.point_bytes as u32).to_be_bytes());
            t.extend((data.len() as u32).to_be_bytes());
            let (code, bytes, positioned) = change::test(&mut s, value, field);
            t.extend([code, positioned as u8]);
            t.extend((bytes as u32).to_be_bytes());
            let mut l = RecordLoan::default();
            l.values(&position.order);
            l.values(&selection);
            t.push(l.meta.len() as u8);
            for v in l.meta {
                t.extend(v.to_be_bytes())
            }
            t.extend(l.bytes);
            vector("notice_body", &[&t])
        }
    }
    for target in [MESSAGES, ARCHIVE, OTHER_MESSAGES, 99] {
        for input in [CHAT, OTHER, MESSAGES, ARCHIVE, 99] {
            for tag in 1..=3 {
                let mut t = spec(&SCHEMA);
                let slot = SCHEMA.collections.iter().position(|c| c.id == target);
                let code = match tag {
                    _ if slot.is_none() => 0,
                    1 => 1,
                    2 if input == target => 2,
                    3 if SCHEMA.bound(input, target).is_ok() => 3,
                    _ => 0,
                };
                t.extend([
                    tag,
                    target as u8,
                    input as u8,
                    code,
                    slot.unwrap_or_default() as u8,
                ]);
                vector("notice", &[&t])
            }
        }
    }
    for schema in [&SCHEMA, &APART_SCHEMA] {
        let c = &schema.collections[0];
        let d = Descriptor {
            collections: std::slice::from_ref(c),
            sources: &[],
        };
        let pk = primary_key(c, &key("a")).unwrap();
        let order = order_key(c, &position, 3).unwrap();
        let prefix = c.prefix_key(&all().prefix).unwrap();
        let pos = c.position_key(&position).unwrap();
        let mut fields = vec![];
        if let Some(m) = marker(c) {
            (m.keys)(c, &pk, &mut fields)
        }
        for bits in 0..16u8 {
            let mut t = spec(&d);
            t.extend([c.id as u8, bits]);
            let lo = if bits & 1 != 0 { pos.as_slice() } else { &[0] };
            let hi = if bits & 2 != 0 { pos.as_slice() } else { &[2] };
            let key = if bits & 4 != 0 { &pk } else { &order };
            let actual = key
                .strip_prefix(order[..19 + prefix.len()].as_ref())
                .filter(|p| bits & 8 == 0 && lo < *p && *p < hi);
            t.push(actual.map_or(0, |p| (key.len() - p.len()) as u8));
            for b in [
                prefix.as_slice(),
                lo,
                hi,
                key,
                &pk,
                fields.first().map_or(&[][..], Vec::as_slice),
            ] {
                blob(&mut t, b)
            }
            vector("notice_enter", &[&t])
        }
    }
    let mut map = Map::new();
    let mut seed = 913u32;
    let mut trace = vec![];
    for i in 0..160u8 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let key = ((seed >> 8) % 15) as u8;
        let op = if i == 111 { 2 } else { (seed % 3 == 0) as u8 };
        match op {
            0 => {
                map.insert(key, i);
            }
            1 => {
                map.remove(&key);
            }
            _ => map.clear(),
        }
        trace.extend([op, key, i, map.len() as u8]);
        for (&k, &v) in map.iter() {
            trace.extend([k, v])
        }
    }
    vector("view_index", &[&trace])
}

use crate::{
    fixture::*,
    jobs::Jobs,
    marks::{cut_prefix, split_version, Cover},
    original::{marker, order_prefix, primary_key, PrimaryRecord},
    positions::catalog,
    store_refusal, vector, SpanKeys,
};
use exact_collection_api::*;
use exact_store_api::{Bound, Range, Refusal as Failure};
use std::cell::RefCell;
struct Log {
    trace: RefCell<Vec<u8>>,
    mode: u8,
}
fn blob(t: &mut Vec<u8>, v: &[u8]) {
    t.push(v.len().try_into().unwrap());
    t.extend(v)
}
impl Log {
    fn range(
        &self,
        q: Range<'_>,
        visit: &mut dyn FnMut(&[u8], &[u8]) -> bool,
    ) -> Result<(), Failure> {
        let mut t = self.trace.borrow_mut();
        let points = matches!(q.lo, Bound::Excluded(_));
        let lo = match q.lo {
            Bound::Included(k) | Bound::Excluded(k) => k,
            _ => panic!(),
        };
        let Bound::Excluded(hi) = q.hi else { panic!() };
        t.extend([if points { 3 } else { 4 }, q.reverse as u8, q.limit as u8]);
        blob(&mut t, lo);
        blob(&mut t, hi);
        let mut keys = vec![];
        if points && self.mode & 1 != 0 {
            let head = cut_prefix(7, b"p");
            keys.push([head.as_slice(), &[4], &0u64.to_be_bytes()].concat());
            if self.mode & 8 != 0 {
                let mut bad = vec![5, 1];
                bad.resize(2 + usize::from(self.mode >> 4), 1);
                keys.push([head.as_slice(), &bad].concat())
            }
        } else if !points {
            for v in [2, 3, 6, 7] {
                keys.push([&lo[..20], &[v]].concat())
            }
        }
        if q.reverse {
            keys.reverse()
        }
        for key in keys
            .iter()
            .filter(|k| lo < k.as_slice() && k.as_slice() < hi)
            .take(q.limit)
        {
            blob(&mut t, key);
            if !visit(key, &[]) {
                break;
            }
        }
        t.push(0);
        Ok(())
    }
}
struct Engine {
    store: Log,
    jobs: Jobs,
}
fn at_encoded(
    s: &Log,
    _: &Jobs,
    _: u32,
    _: &[u8],
    cut: &[u8],
    before: bool,
) -> Result<Cover, Refusal> {
    let g = if cut == [4] { 3 } else { 1 };
    let load = if (s.mode & 2 != 0 && g == 3) || s.mode & 4 != 0 {
        0
    } else {
        1
    };
    s.trace
        .borrow_mut()
        .extend([1, before as u8, cut[0], load, g]);
    Cover::decode(&[load, 0, 0, 0, 0, 0, 0, 0, g])
}
fn visit_order(
    s: &Log,
    r: Range<'_>,
    mut visit: impl FnMut(&[u8]) -> Result<(), Refusal>,
) -> Result<(), Refusal> {
    s.range(r, &mut |k, _| {
        visit(k).unwrap();
        true
    })
    .map_err(store_refusal)
}
struct Reader<'a> {
    engine: &'a Engine,
    keys: SpanKeys,
    collection: &'a Collection<'a>,
    cut_family: Vec<u8>,
}
struct Side {
    positions: Vec<(Vec<u8>, u64)>,
    stop: Option<u8>,
    target: Option<usize>,
}
fn end(_: bool) -> u8 {
    0
}
impl Reader<'_> {
    fn gap(&self, _: &[u8], _: bool) -> Result<u8, Refusal> {
        Ok(6)
    }
    /*scan*/
}
pub fn cases() {
    for mode in (0..16u8).chain([25, 41, 57, 73, 89, 105]) {
        for forward in [true, false] {
            for limit in [1usize, 2, 3, 4, 5] {
                let engine = Engine {
                    store: Log {
                        trace: RefCell::default(),
                        mode,
                    },
                    jobs: Jobs::new(),
                };
                let r = Reader {
                    engine: &engine,
                    keys: SpanKeys {
                        prefix: vec![112],
                        lo: vec![1],
                        hi: vec![9],
                    },
                    collection: &SCHEMA.collections[0],
                    cut_family: cut_prefix(7, b"p"),
                };
                let at = if forward { 1 } else { 9 };
                let mut t = vec![forward as u8, limit as u8, at];
                let result = r.scan(vec![at], forward, limit);
                t.extend(engine.store.trace.take());
                t.push(255);
                match result {
                    Ok(side) => {
                        t.push(side.stop.unwrap_or(5));
                        for (k, g) in side.positions {
                            t.extend([k[0], g as u8])
                        }
                    }
                    Err(Refusal::DamagedStore) => t.push(7),
                    _ => panic!(),
                }
                vector("scan", &[&t])
            }
        }
    }
    for schema in [&SCHEMA, &APART_SCHEMA] {
        let c = &schema.collections[0];
        let mark = marker(c);
        let pk = primary_key(c, &key("a")).unwrap();
        let row = message("a", 2.);
        let mut record = PrimaryRecord {
            identity: Identity {
                collection: c.id,
                key: key("a"),
            },
            position: c.position(&row).unwrap(),
            body: row.clone(),
            stamp: 4,
            generation: 2,
            apart: vec![],
        };
        let mut field = None;
        if let Some(m) = mark {
            let s = (m.stored)(c, &pk, &row, &[]).unwrap();
            record.body = s.body;
            record.apart = s.summaries;
            field = s.writes.into_iter().next().and_then(|e| e.1)
        }
        let raw = record.encode(mark).unwrap();
        for kind in 0..6 {
            let mut t = vec![];
            let w = catalog(std::slice::from_ref(c), &[]);
            t.push(w.len() as u8);
            for v in w {
                t.extend(v.to_be_bytes())
            }
            let put = match kind {
                1 => field.clone(),
                2 => Some(vec![255]),
                3 => Some(b"edited".to_vec()),
                _ => None,
            };
            let mut old = record.clone();
            old.body = row.clone();
            if kind == 5 {
                for summary in &mut old.apart {
                    summary.length += 1
                }
            }
            let held = if kind >= 4 {
                Some((&old.body, &old.apart[..]))
            } else {
                None
            };
            let mut patched = record.clone();
            let ok = match mark {
                None => Some(true),
                Some(m) => (m.complete)(c, &mut patched.body, &patched.apart, &[put.clone()], held),
            };
            let loan = if held.is_some() {
                RecordLoan::primary(&old)
            } else {
                RecordLoan::default()
            };
            t.push(loan.meta.len() as u8);
            for word in loan.meta {
                t.extend(word.to_be_bytes())
            }
            blob(&mut t, &loan.bytes);
            blob(&mut t, &raw);
            t.push(put.is_some() as u8);
            blob(&mut t, put.as_deref().unwrap_or_default());
            t.push(ok.map_or(2, |v| v as u8));
            if ok == Some(true) {
                patched.body.write(&mut t).unwrap()
            }
            vector("patch", &[&t])
        }
    }
}

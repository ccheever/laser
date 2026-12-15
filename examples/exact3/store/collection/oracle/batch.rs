use crate::{fixture::*, original::order_prefix, positions::catalog, vector};
use exact_collection_api::{Collection, Descriptor, Position, Refusal, Row, Value};
use std::cell::RefCell;
struct Old {
    stamp: u64,
    generation: u64,
    position: u64,
}
mod coverage {
    pub(super) fn at_row(
        trace: &std::cell::RefCell<Vec<u8>>,
        jobs: u64,
        _: &exact_collection_api::Collection<'_>,
        _: &u64,
    ) -> Result<u64, exact_collection_api::Refusal> {
        trace.borrow_mut().push(1);
        Ok(jobs)
    }
}
struct History(bool);
impl History {
    fn protected(&self, tickets: &RefCell<Vec<u8>>, _: u32, _: &[u8], _: u64) -> bool {
        tickets.borrow_mut().push(2);
        self.0
    }
}
struct Probe<'a> {
    store: &'a RefCell<Vec<u8>>,
    jobs: u64,
    ticket_edits: History,
    tickets: &'a RefCell<Vec<u8>>,
}
struct Point {
    key: Vec<u8>,
}
impl Probe<'_> {
    fn offer(
        &self,
        old: Option<Old>,
        capture: u64,
        collection: &Collection<'_>,
    ) -> Result<u8, Refusal> {
        let point = Point { key: vec![1] };
        /*protect*/
        {
            return Ok(4);
        }
        Ok(3)
    }
}
fn spec(s: &Descriptor<'_>) -> Vec<u8> {
    let a = catalog(s.collections, s.sources);
    let mut t = vec![a.len() as u8];
    for n in a {
        t.extend(n.to_be_bytes())
    }
    t
}
fn blob(t: &mut Vec<u8>, b: &[u8]) {
    t.push(b.len().try_into().unwrap());
    t.extend(b)
}
fn bounds(t: &mut Vec<u8>, id: u32, generation: u64, prefix: &[u8], lo: &[u8], hi: &[u8]) {
    let prefix = order_prefix(id, prefix, generation);
    let lower = [prefix.as_slice(), lo].concat();
    let upper = [prefix.as_slice(), hi].concat();
    blob(t, &lower);
    blob(t, &upper)
}
pub fn cases() {
    let c = &SCHEMA.collections[0];
    for i in 0..32u8 {
        let trace = RefCell::default();
        let p = Probe {
            store: &trace,
            tickets: &trace,
            jobs: (i & 2) as u64,
            ticket_edits: History(i & 4 != 0),
        };
        let stamp = i >> 3;
        let old = (i & 1 != 0).then_some(Old {
            stamp: stamp as u64,
            generation: 2,
            position: 0,
        });
        let code = p.offer(old, 2, c).unwrap();
        vector("protect", &[&[i, code], &trace.take()])
    }
    for id in [MESSAGES, ARCHIVE, OTHER_MESSAGES, 99] {
        for source in [CHAT, OTHER, 78] {
            for kind in 1..=4 {
                for bits in 0..4 {
                    let mut t = spec(&SCHEMA);
                    let issuer = source ^ (bits & 1);
                    let target = id ^ (bits & 2);
                    let hole = bits & 1 != 0;
                    let result = match SCHEMA.bound(source, id) {
                        Err(_) => 8,
                        Ok(_) if kind == 4 && (target != id || issuer != source) => 9,
                        Ok(_) if kind == 4 => 5,
                        Ok(_) if kind == 3 && hole => 4,
                        Ok(_) => kind,
                    };
                    let slot = SCHEMA
                        .collections
                        .iter()
                        .position(|c| c.id == id)
                        .unwrap_or(0);
                    t.extend([
                        source as u8,
                        id as u8,
                        kind,
                        issuer as u8,
                        target as u8,
                        hole as u8,
                        result,
                        slot as u8,
                    ]);
                    vector("delta", &[&t])
                }
            }
        }
    }
    for row in [message("a", 1.), message("b", 0.)] {
        let position = c.position(&row).unwrap();
        let at = c.position_key(&position).unwrap();
        for prefix in [
            vec![],
            vec![position.order[0].clone()],
            vec![Value::Text("else".into())],
        ] {
            for lo in [vec![0], at.clone(), vec![255]] {
                for hi in [at.clone(), vec![255]] {
                    for unique in [true, false] {
                        let mut input = RecordLoan::default();
                        input.values(&position.order);
                        input.values(&position.key);
                        input.values(&prefix);
                        let mut t = spec(&Descriptor {
                            collections: std::slice::from_ref(c),
                            sources: &[],
                        });
                        t.push(input.meta.len() as u8);
                        for w in input.meta {
                            t.extend(w.to_be_bytes())
                        }
                        blob(&mut t, &input.bytes);
                        blob(&mut t, &lo);
                        blob(&mut t, &hi);
                        t.extend([
                            unique as u8,
                            (position.order.starts_with(&prefix) && at >= lo && at < hi && unique)
                                as u8,
                        ]);
                        bounds(&mut t, c.id, 5, b"abc", &lo, &hi);
                        vector("offer", &[&t])
                    }
                }
            }
        }
    }
}

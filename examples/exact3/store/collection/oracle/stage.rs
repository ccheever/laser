use crate::{origin_fixture::*, positions::catalog, vector};
use exact_collection::{Engine, ProjectedOrigin};
use exact_collection_api::{origin::*, Row, Value};
use exact_store_api::{Batch, Durability, Range, Refusal, Space, Store};
use exact_store_memory::{Directories, Memory};
use std::cell::RefCell;
type Data = Vec<u8>;
struct Trace(Memory, RefCell<Data>);
fn blob(t: &mut Data, b: Option<&[u8]>) {
    if let Some(item) = b {
        t.push((1 + item.len()).try_into().unwrap());
        t.extend(item)
    } else {
        t.push(0)
    }
}
impl Store for Trace {
    fn get(&self, k: &[u8]) -> Result<Option<Data>, Refusal> {
        self.0.get(k)
    }
    fn get_many(&self, k: &[&[u8]]) -> Result<Vec<Option<Data>>, Refusal> {
        let values = self.0.get_many(k)?;
        let mut t = self.1.borrow_mut();
        t.extend([1, k.len() as u8]);
        for (key, value) in k.iter().zip(values.iter()) {
            blob(&mut t, Some(key));
            blob(&mut t, value.as_deref())
        }
        Ok(values)
    }
    fn range(&self, r: Range<'_>, f: &mut dyn FnMut(&[u8], &[u8]) -> bool) -> Result<(), Refusal> {
        let mut t = self.1.borrow_mut();
        for b in [r.lo, r.hi] {
            let (included, key) = match b {
                Bound::Included(k) => (1, k),
                Bound::Excluded(k) => (0, k),
                _ => panic!(),
            };
            t.push(included);
            blob(&mut t, Some(key));
        }
        self.0.range(r, f)
    }
    fn commit(&mut self, b: &Batch, d: Durability) -> Result<(), Refusal> {
        assert_eq!(d, Durability::Strict);
        let mut t = self.1.borrow_mut();
        t.extend([2, b.entries().count() as u8]);
        for (k, v) in b.entries() {
            blob(&mut t, Some(k));
            blob(&mut t, v)
        }
        self.0.commit(b, d)
    }
    fn maintain(&mut self) -> Result<bool, Refusal> {
        self.0.maintain()
    }
    fn space(&self) -> Result<Space, Refusal> {
        self.0.space()
    }
}
pub fn cases() {
    range_cases();
    identities();
    use OriginRefusal::*;
    use Write::*;
    for linked in [false, true] {
        let c = if linked { PROJECTED } else { COLLECTION };
        let desc = exact_collection_api::Descriptor {
            collections: &[c],
            sources: &[],
        };
        let spec = catalog(desc.collections, desc.sources);
        let set = |id: &str, title: &str| Set {
            key: key(id),
            fields: vec![(9, Value::Text(title.into()))],
        };
        let a = row("a", "A");
        let b = row("b", "B");
        let bad = Row {
            shape: 0,
            ..b.clone()
        };
        for writes in [
            vec![Put(a.clone())],
            vec![Put(b.clone()), Remove(key("a"))],
            vec![Add(a.clone())],
            vec![Add(b.clone()), Add(b.clone())],
            vec![Remove(key("a")), Add(row("a", "C"))],
            vec![Put(b.clone()), Remove(key("b"))],
            vec![Remove(key("a")), Remove(key("a"))],
            vec![set("a", "C")],
            vec![set("a", "B"), set("a", "C")],
            vec![Add(b.clone()), set("b", "D")],
            vec![set("b", "D")],
            vec![Remove(key("a")), set("a", "D")],
            vec![Put(bad.clone()), Put(a.clone())],
            vec![Add(a.clone()), Put(bad.clone())],
            vec![Set {
                key: key("a"),
                fields: vec![(3, Value::Text("c".into()))],
            }],
            vec![Remove(vec![Value::Boolean(true)])],
        ] {
            let dirs = Directories::default();
            let mut e = Engine::new_origin_selected(
                &desc,
                Trace(store(&dirs), RefCell::default()),
                APP,
                NAME,
                if linked { ProjectedOrigin::LINKS } else { None },
            )
            .unwrap();
            let zero = OriginPort::open(&mut e, APP, NAME).unwrap();
            let EditDelivery::Answer(EditReply::Committed { head, .. }) =
                e.edit(input(1, zero, vec![Add(a.clone())]))
            else {
                panic!()
            };
            e.store().1.borrow_mut().clear();
            let mut t = vec![spec.len() as u8];
            for w in &spec {
                t.extend(w.to_be_bytes())
            }
            t.extend([linked as u8, writes.len() as u8]);
            for w in writes.clone() {
                let (tag, loan, fields) = write_loan(w);
                t.extend([
                    tag as u8,
                    loan.meta.len() as u8,
                    loan.bytes.len() as u8,
                    fields.len() as u8,
                ]);
                for x in loan.meta {
                    t.extend(x.to_be_bytes())
                }
                t.extend(loan.bytes);
                for f in fields {
                    t.extend(f.to_be_bytes())
                }
            }
            let answer = e.edit(input(2, head, writes));
            t.extend(e.store().1.take());
            match answer {
                EditDelivery::Answer(EditReply::Committed { .. }) => (),
                EditDelivery::Answer(EditReply::Refused { why, .. }) => {
                    let (code, index, reason) = match why {
                        KeyPresent { index } => (11, index, 0),
                        KeyMissing { index } => (12, index, 0),
                        InvalidWrite { index, reason } => (13, index, reason as u8 + 1),
                        _ => panic!("{why:?}"),
                    };
                    t.extend([code, index as u8, reason])
                }
                _ => panic!(),
            }
            vector("stage", &[&t]);
        }
    }
}
use crate::original::PrimaryRecord;

use crate::original::{family_key, read_primary};
use exact_collection_api::{Collection, Cut, Position};
use exact_store_api::{Bound, Refusal as StoreRefusal};
fn range_cases() {
    let dirs = Directories::default();
    let trace = Trace(store(&dirs), RefCell::default());
    for reverse in [false, true] {
        for order in ["a", "b", "c"] {
            let p = Position {
                order: key(order),
                key: key("b"),
            };
            for (tag, from) in [
                Cut::Low,
                Cut::Before(p.clone()),
                Cut::After(p.clone()),
                Cut::High,
            ]
            .into_iter()
            .enumerate()
            {
                visit_primaries(&trace, &COLLECTION, 1, &from, reverse, 3, |_| panic!()).unwrap();
                let mut t = vec![tag as u8, reverse as u8];
                for k in [&p.order, &p.key] {
                    blob(
                        &mut t,
                        Some(&crate::original::primary_key(&COLLECTION, k).unwrap()),
                    )
                }
                t.extend(trace.1.take());
                vector("primary_range", &[&t]);
            }
        }
    }
}

fn identities() {
    use exact_collection_api::Identity;
    for generation in [0, 1] {
        for stamp in [0, 1, 2, 3] {
            for id in ["a", "b"] {
                let body = row("a", "title");
                let position = COLLECTION.position(&body).unwrap();
                let identity = Identity {
                    collection: ID,
                    key: key(id),
                };
                let mut loan = RecordLoan::default();
                loan.values(&identity.key);
                loan.values(&position.key);
                let primary = PrimaryRecord {
                    body,
                    identity,
                    position,
                    generation,
                    stamp,
                    apart: vec![],
                };
                let valid = check_primary(&primary, 2).is_ok();
                let mut t = vec![
                    generation as u8,
                    stamp as u8,
                    valid as u8,
                    loan.meta.len() as u8,
                ];
                for x in loan.meta {
                    t.extend(x.to_be_bytes())
                }
                t.extend(loan.bytes);
                vector("identity", &[&t]);
            }
        }
    }
}

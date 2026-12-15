use crate::{fixture::*, layouts::prepare, positions::catalog, vector};
use exact_collection_api::{Descriptor, DescriptorError, Refusal as R};
use exact_store_api::{Bound, Range, Refusal, StoreRead, Value};
use std::cell::{Cell, RefCell};

struct Trace {
    bytes: RefCell<Vec<u8>>,
    stored: Option<Value>,
    visit: Cell<u8>,
    fail: u8,
    occupied: u8,
    short: bool,
}
fn blob(dst: &mut Vec<u8>, value: Option<&[u8]>) {
    if let Some(bytes) = value {
        dst.push(1 + bytes.len() as u8);
        dst.extend(bytes)
    } else {
        dst.push(0)
    }
}
impl Trace {
    fn reads(&self, mode: u8, keys: &[&[u8]]) -> Result<Vec<Option<Value>>, Refusal> {
        let mut t = self.bytes.borrow_mut();
        t.extend([mode, keys.len() as u8]);
        for k in keys {
            blob(&mut t, Some(k))
        }
        if self.fail == 1 {
            t.extend([5, 0, 0]);
            return Err(Refusal::Busy);
        }
        let mut vs = vec![self.stored.clone(); keys.len()];
        if mode == 1 && self.short {
            vs.pop();
        }
        t.extend([0, 0, vs.len() as u8]);
        for v in &vs {
            blob(&mut t, v.as_deref())
        }
        Ok(vs)
    }
}
impl StoreRead for Trace {
    fn read(&self, key: &[u8]) -> Result<Option<Value>, Refusal> {
        Ok(self.reads(5, &[key])?.pop().unwrap())
    }
    fn read_many(&self, keys: &[&[u8]]) -> Result<Vec<Option<Value>>, Refusal> {
        self.reads(1, keys)
    }
    fn visit(&self, r: Range<'_>, f: &mut dyn FnMut(&[u8], &[u8]) -> bool) -> Result<(), Refusal> {
        let (Bound::Included(lo), Bound::Excluded(hi)) = (r.lo, r.hi) else {
            panic!()
        };
        assert_eq!((r.limit, r.reverse), (1, false));
        let mut t = self.bytes.borrow_mut();
        t.extend([2, 2]);
        blob(&mut t, Some(lo));
        blob(&mut t, Some(hi));
        let i = self.visit.get() + 1;
        self.visit.set(i);
        let found = i == self.occupied;
        if found {
            assert!(!f(lo, &[]))
        }
        if self.fail == i + 1 {
            t.extend([7, found as u8, 0]);
            return Err(Refusal::HostFailure(String::new()));
        }
        t.extend([0, found as u8, 0]);
        Ok(())
    }
}
pub fn cases() {
    for base in [&SCHEMA, &APART_SCHEMA] {
        for local in [false, true] {
            let schema = Descriptor {
                sources: if local { &[] } else { base.sources },
                collections: base.collections,
            };
            let spec = catalog(schema.collections, schema.sources);
            let mut desc = vec![spec.len().try_into().unwrap()];
            for x in spec {
                desc.extend(x.to_be_bytes())
            }
            desc.push(local as u8);
            for (i, stored) in [
                None,
                Some(vec![]),
                Some(vec![0]),
                Some(vec![1]),
                Some(vec![0; 2]),
                Some(vec![0; 54]),
                Some(vec![0, 0, 0, 50]),
                Some(vec![0, 0, 0, 50, 0]),
                Some(vec![0, 0, 0, 70]),
            ]
            .into_iter()
            .enumerate()
            {
                for (fail, occupied, short) in [
                    (0, 0, false),
                    (1, 0, false),
                    (2, 0, false),
                    (3, 0, false),
                    (0, 1, false),
                    (0, 2, false),
                    (0, 0, true),
                ] {
                    if i > 0 && (fail != 0 || occupied != 0 || short) {
                        continue;
                    }
                    let store = Trace {
                        bytes: RefCell::default(),
                        stored: stored.clone(),
                        visit: Cell::new(0),
                        fail,
                        occupied,
                        short,
                    };
                    let result = if local {
                        prepare::<true>(&schema, &store)
                    } else {
                        prepare::<false>(&schema, &store)
                    };
                    let mut t = store.bytes.into_inner();
                    let mut first = 1u64 << 32;
                    let mut writes = vec![];
                    let (code, id, why) = match result {
                        Ok(batch) => {
                            if let Some((id, b)) = batch {
                                first = id.into();
                                for (k, v) in b.entries() {
                                    blob(&mut writes, Some(k));
                                    blob(&mut writes, v)
                                }
                            }
                            (0, 0, 0)
                        }
                        Err(DescriptorError::OwnershipChanged(id)) => (113, id, 0),
                        Err(DescriptorError::PagedOwnershipChanged(id)) => (115, id, 0),
                        Err(DescriptorError::OpenStore(id, r)) => (
                            114,
                            id,
                            match r {
                                R::Busy => 15,
                                R::DamagedStore => 17,
                                R::HostFailure => 20,
                                R::SchemaChanged => 21,
                                _ => panic!(),
                            },
                        ),
                        Err(e) => panic!("{e:?}"),
                    };
                    t.extend([0, code, why]);
                    t.extend(id.to_be_bytes());
                    t.extend(first.to_be_bytes());
                    t.extend(writes);
                    vector("layout", &[&desc, &t]);
                }
            }
        }
    }
}

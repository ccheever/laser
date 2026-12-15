use crate::{
    cp::{self as checkpoint, Checkpoint},
    original::{family_key, head_key, state_key},
    positions::catalog,
    reload::*,
    vector,
};
use exact_collection::layout::layout_key;
use exact_collection_api::{
    origin::collection_id, store_refusal, Collection, Descriptor, DescriptorError, Layout,
    Projection, Refusal, Scalar, Source, SourceId, Wire,
};
use exact_store_api::{Bound, Range, Refusal as E, StoreRead, Value};
use std::cell::RefCell;
struct Host {
    head: Option<Value>,
    layout: Option<Value>,
    state: bool,
    fault: u8,
    trace: RefCell<Vec<u8>>,
}
impl StoreRead for Host {
    fn read(&self, k: &[u8]) -> Result<Option<Value>, E> {
        self.trace.borrow_mut().extend(k);
        if k == head_key(SOURCE) {
            return if self.fault == 1 {
                Err(E::Busy)
            } else {
                Ok(self.head.clone())
            };
        }
        match self.fault {
            3 => Err(E::Busy),
            4 => Ok(Some(vec![])),
            _ => Ok(None),
        }
    }
    fn read_many(&self, keys: &[&[u8]]) -> Result<Vec<Option<Value>>, E> {
        self.trace.borrow_mut().extend(keys.concat());
        match self.fault {
            1 => Err(E::Busy),
            2 => Ok(vec![]),
            _ => Ok(vec![
                self.head.clone(),
                self.state.then(Vec::new),
                self.layout.clone(),
            ]),
        }
    }
    fn visit(&self, r: Range<'_>, f: &mut dyn FnMut(&[u8], &[u8]) -> bool) -> Result<(), E> {
        let (Bound::Included(a), Bound::Excluded(b)) = (r.lo, r.hi) else {
            panic!()
        };
        assert_eq!((r.limit, r.reverse), (1, false));
        self.trace.borrow_mut().extend([a, b].concat());
        if self.fault == 5 {
            return Err(E::Busy);
        }
        if self.fault == 6 {
            assert!(!f(a, &[]))
        }
        Ok(())
    }
}
fn why(e: Refusal) -> u8 {
    match e {
        Refusal::Busy => 15,
        Refusal::DamagedStore => 17,
        Refusal::SchemaChanged => 21,
        Refusal::WrongSource => 7,
        _ => panic!("{e:?}"),
    }
}
fn spec(s: &Descriptor<'_>) -> Vec<u8> {
    let words = catalog(s.collections, s.sources);
    let mut v = vec![words.len() as u8];
    for w in words {
        v.extend(w.to_be_bytes())
    }
    v
}
fn admit(s: &Descriptor<'_>, source: u32) {
    let mut t = spec(s);
    t.extend(source.to_be_bytes());
    use DescriptorError::*;
    let (code, a, b) = match PagedCollection::admit(s, source, APP, NAME) {
        Ok(p) => (0, 0, p.rank.map_or(u32::MAX, |i| i as u32)),
        Err(UnknownCollection(source, id)) => (110, source, id),
        Err(InvalidPrefix(id)) => (109, id, 0),
        Err(OpenStore(id, Refusal::WrongShape)) => (114, id, 9),
        Err(EmptyPrimary(id)) => (108, id, 0),
        Err(ApartField(id,n))=>(106,id,n),
        Err(e) => panic!("{e:?}"),
    };
    t.push(code);
    t.extend(a.to_be_bytes());
    t.extend(b.to_be_bytes());
    vector("page_admit", &[&t]);
}
pub fn cases() {
    for order in ORDERS {
        let s = schema(order);
        admit(s, SOURCE);
        admit(s, SOURCE + 1);
        let c = &s.collections[0];
        for modified in [
            Collection {
                prefix_len: 1,
                ..*c
            },
            Collection { primary: &[], ..*c },
            Collection {
                order: &[Projection {
                    field: 3,
                    descending: true,
                }],
                ..*c
            },
            Collection {
                order: &[Projection {
                    field: 2,
                    descending: false,
                }],
                ..*c
            },
        ] {
            admit(
                &Descriptor {
                    collections: &[modified],
                    sources: s.sources,
                },
                SOURCE,
            )
        }
        let p = PagedCollection::admit(s, SOURCE, APP, NAME).unwrap();
        let fields = apart_fields(c).collect::<Vec<_>>();
        let valid = p.encode_head(3).unwrap();
        let saved = Checkpoint::new(1, 2, true, [19; 32]).write();
        let layout = [fields.clone(), SOURCE.to_be_bytes().to_vec(), saved].concat();
        for i in 0..28 {
            let mut head = valid.clone();
            let mut bytes = layout.clone();
            let mut state = true;
            let mut fault = 0;
            match i {
                0 => (),
                1 => head[13] ^= 1,
                2 => *head.last_mut().unwrap() ^= 1,
                3 => head.truncate(9),
                4 => bytes[fields.len()] ^= 1,
                5 => bytes.truncate(5),
                6 => bytes[fields.len() + 4] = 7,
                7 => head[7] = 1,
                8 => state = false,
                9 => head = 1u64.to_be_bytes().to_vec(),
                10 => head[17 + APP.len()] ^= 1,
                11 => {
                    if fields.is_empty() {
                        bytes.push(1)
                    } else {
                        bytes[0] ^= 1
                    }
                }
                12 => {
                    bytes[fields.len() + 4] = 3;
                    bytes[fields.len() + 12] = 2;
                    bytes.extend(0u32.to_be_bytes());
                    bytes.extend(1u32.to_be_bytes())
                }
                13..=16 => fault = i - 12,
                _ => {
                    head.clear();
                    state = false;
                    bytes.clear();
                    match i {
                        17 => (),
                        18 => head = 0u64.to_be_bytes().to_vec(),
                        19 => bytes = fields.clone(),
                        20 => bytes = vec![5; 4],
                        21 => bytes = vec![0],
                        22 => bytes = vec![1],
                        23 => bytes = layout.clone(),
                        24 => state = true,
                        25 => fault = 5,
                        26 => fault = 6,
                        27 => (),
                        _ => unreachable!(),
                    }
                }
            }
            let host = Host {
                head: (!head.is_empty() || i == 27).then_some(head),
                layout: (!bytes.is_empty()).then_some(bytes),
                state,
                fault,
                trace: Default::default(),
            };
            let mut t = spec(s);
            t.extend([fault, state as u8, host.head.is_some() as u8]);
            for v in [
                &fields[..],
                host.head.as_deref().unwrap_or_default(),
                host.layout.as_deref().unwrap_or_default(),
            ] {
                t.push(v.len() as u8);
                t.extend(v)
            }
            t.extend(p.declaration);
            let flat = check_flat_sources(s, &host);
            match flat {
                Ok(()) => t.extend([0, 0]),
                Err(DescriptorError::PagedSourceOwnershipChanged(id)) => {
                    assert_eq!(id, SOURCE);
                    t.extend([116, 0])
                }
                Err(DescriptorError::OpenStore(id, r)) => {
                    assert_eq!(id, c.id);
                    t.extend([114, why(r)])
                }
                e => panic!("{e:?}"),
            }
            match p.resume(&host, Refusal::SchemaChanged, |r| r) {
                Ok((seq, saved)) => {
                    t.push(if saved.is_some() { 51 } else { 50 });
                    t.extend(seq.to_be_bytes());
                    if let Some(x) = saved {
                        t.extend(x.write())
                    }
                }
                Err(r) => t.push(why(r)),
            }
            match p.prepare_open(&host) {
                Ok(prepared) => t.push(if prepared.1 {
                    52
                } else if host.head.as_ref().is_some_and(|v| v.len() > 8) {
                    51
                } else {
                    50
                }),
                Err(DescriptorError::PagedOwnershipChanged(id)) => {
                    assert_eq!(id, c.id);
                    t.push(115)
                }
                Err(DescriptorError::OpenStore(id, r)) => {
                    assert_eq!(id, c.id);
                    t.push(why(r))
                }
                Err(e) => panic!("{e:?}"),
            }
            t.extend(host.trace.take());
            vector("page_resume", &[&t]);
        }
    }
    let empty = Descriptor {
        collections: &[],
        sources: &[Source {
            id: SOURCE,
            collections: &[],
        }],
    };
    let host = Host {
        head: None,
        layout: None,
        state: false,
        fault: 1,
        trace: Default::default(),
    };
    assert!(matches!(
        check_flat_sources(&empty, &host),
        Err(DescriptorError::OpenSource(SOURCE, Refusal::Busy))
    ));
    vector("empty_source", &[&spec(&empty), &host.trace.take()]);
}

use crate::{fixture::*, positions::catalog, vector};
use exact_collection::Engine;
use exact_collection_api::*;
use exact_store_api::{Batch as Write, Durability as Flush, Store, StoreDirectory};
use exact_store_api::{Range, Refusal as Failure, Space};
use exact_store_memory::Directories;
use std::path::Path;
pub fn cases() {
    for head in [
        None,
        Some(vec![]),
        Some(vec![0; 8]),
        Some(7u64.to_be_bytes().to_vec()),
        Some(vec![3; 9]),
    ] {
        for state in [None, Some(vec![]), Some(vec![1, 2])] {
            for count in 0..4u8 {
                let store = Directories::default().open(Path::new("resume"), 1).unwrap();
                let e = Engine::new(&SCHEMA, Script(store, Default::default())).unwrap();
                let mut reply = vec![head.clone(), state.clone()];
                reply.resize(count.into(), None);
                e.store().1.replace(Some(reply));
                let (ok, value) = match e.resume(CHAT) {
                    Ok(v) => (1, v.head),
                    Err(Refusal::DamagedStore) => (0, 0),
                    _ => panic!(),
                };
                vector(
                    "engine_resume",
                    &[
                        &[count, head.is_some() as u8, state.is_some() as u8, ok],
                        &value.to_be_bytes(),
                        head.as_deref().unwrap_or_default(),
                    ],
                )
            }
        }
    }
    for local in [false, true] {
        for schema in [&SCHEMA, &APART_SCHEMA] {
            let missing = Descriptor {
                sources: &[],
                collections: schema.collections,
            };
            let locals = [Collection {
                holding: Holding::Resident,
                ..schema.collections[0]
            }];
            let resident = Descriptor {
                sources: &[],
                collections: &locals,
            };
            for s in [schema, &missing, &resident] {
                let words = catalog(s.collections, s.sources);
                let mut buf = vec![words.len().try_into().unwrap()];
                for w in words {
                    buf.extend(w.to_be_bytes())
                }
                let store = Directories::default()
                    .open(Path::new("bindings"), 1)
                    .unwrap();
                let engine = if local {
                    Engine::new_with_local_collections(s, store)
                } else {
                    Engine::new(s, store)
                };
                buf.extend([local as u8, engine.is_ok() as u8]);
                if let Ok(mut e) = engine {
                    for id in [CHAT, OTHER, MESSAGES, ARCHIVE, OTHER_MESSAGES, 99] {
                        let source = e.resume(id).is_ok();
                        let slot = s.collections.iter().position(|c| c.id == id);
                        let owner = e
                            .source_grant(0)
                            .begin_page(id, all())
                            .ok()
                            .map(|t| t.source);
                        buf.extend([
                            id as u8,
                            source as u8,
                            slot.map_or(255, |i| i as u8),
                            owner.map_or(255, |i| i as u8),
                        ]);
                    }
                }
                vector("engine_find", &[&buf])
            }
        }
    }
    for prior in [vec![], vec![0], vec![3, 4]] {
        for expected in [vec![], vec![0], vec![3], vec![3, 4]] {
            let store = Directories::default()
                .open(Path::new("advance"), 1)
                .unwrap();
            let mut engine = Engine::new(&SCHEMA, store).unwrap();
            let mut input = batch(1, []);
            input.state = SourceState::Advance(Advance {
                expected: vec![],
                next: prior.clone(),
            });
            let mut grant = engine.source_grant_for(CHAT, 1);
            assert!(matches!(grant.apply(&input), ApplyReply::Accepted(_)));
            input.seq = 2;
            input.state = SourceState::Advance(Advance {
                expected: expected.clone(),
                next: vec![23],
            });
            let ok = match grant.apply(&input) {
                ApplyReply::Accepted(_) => 1,
                ApplyReply::Refused(Refusal::StatePrecondition) => 0,
                _ => panic!(),
            };
            let mut v = vec![ok, prior.len() as u8];
            for seq in 0..4 {
                v.push(
                    engine
                        .source_grant(1)
                        .repeated_head(CHAT, seq)
                        .unwrap()
                        .is_some() as u8,
                )
            }
            vector("engine_state", &[&v, &prior, &expected])
        }
    }
}

struct Script<S>(S, std::cell::RefCell<Option<Vec<Option<Vec<u8>>>>>);
impl<S: Store> Store for Script<S> {
    fn get(&self, k: &[u8]) -> Result<Option<Vec<u8>>, Failure> {
        self.0.get(k)
    }
    fn get_many(&self, k: &[&[u8]]) -> Result<Vec<Option<Vec<u8>>>, Failure> {
        match self.1.take() {
            Some(v) => Ok(v),
            None => self.0.get_many(k),
        }
    }
    fn range(&self, r: Range<'_>, v: &mut dyn FnMut(&[u8], &[u8]) -> bool) -> Result<(), Failure> {
        self.0.range(r, v)
    }
    fn commit(&mut self, b: &Write, d: Flush) -> Result<(), Failure> {
        self.0.commit(b, d)
    }
    fn maintain(&mut self) -> Result<bool, Failure> {
        self.0.maintain()
    }
    fn space(&self) -> Result<Space, Failure> {
        self.0.space()
    }
}

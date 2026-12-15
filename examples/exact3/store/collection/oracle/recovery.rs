use crate::{origin_fixture::*, positions::catalog, vector};
use exact_collection::{layout::layout_key, Engine, ProjectedOrigin};
use exact_collection_api::{origin::*, Collection, Descriptor, Source};
use exact_store_api::{Batch, Durability, Operation, Store};
use exact_store_memory::Directories;
fn descriptor(s: &Descriptor<'_>) -> Vec<u8> {
    let words = catalog(s.collections, s.sources);
    let mut t = vec![words.len() as u8];
    for w in words {
        t.extend(w.to_be_bytes())
    }
    t
}
fn framed(t: &mut Vec<u8>, bytes: Option<&[u8]>) {
    match bytes {
        None => t.push(0),
        Some(v) => {
            t.push((v.len() + 1).try_into().unwrap());
            t.extend(v)
        }
    }
}
fn record(t: &mut Vec<u8>, r: Result<OriginHead, OriginRefusal>) {
    use OriginRefusal::*;
    let code: u32 = match &r {
        Ok(_) => 5,
        Err(SourceAssigned) => 301,
        Err(IdCollision) => 302,
        Err(InvalidCatalog) => 303,
        Err(Descriptor) => 304,
        Err(ProductLinks { .. }) => 305,
        Err(OtherApp { .. }) => 306,
        Err(NotOpen) => 307,
        Err(Damaged) => 308,
        Err(RecoveryRequired) => 309,
        Err(Store(StoreWhy::ReopenStore)) => 407,
        Err(e) => panic!("{e:?}"),
    };
    t.extend(code.to_be_bytes());
    if let Err(OtherApp { app, name }) = r {
        framed(t, Some(app.as_bytes()));
        framed(t, Some(name.as_bytes()))
    }
}
fn install(c: Collection<'static>, app: &str, name: &str) -> Vec<u8> {
    let dirs = Directories::default();
    let s = Descriptor {
        collections: &[Collection { ..c }],
        sources: &[],
    };
    let links = if c.key_ascending() {
        None
    } else {
        ProjectedOrigin::LINKS
    };
    let mut e = Engine::new_origin_selected(&s, store(&dirs), app, name, links).unwrap();
    OriginPort::open(&mut e, app, name).unwrap();
    e.store().get(b"O\x01\x01").unwrap().unwrap()
}
pub fn cases() {
    faults();
    projection_cases();
    for (c, app, name, other, other_name) in [
        (COLLECTION, APP, NAME, APP, NAME),
        (PROJECTED, APP, NAME, APP, NAME),
        (
            Collection {
                id: 0x1cb9f4a9,
                ..COLLECTION
            },
            "origin.collision",
            "63212",
            "origin.collision",
            "87",
        ),
        (
            Collection {
                id: 0x6be28016,
                ..COLLECTION
            },
            "dev.example.a61058",
            NAME,
            "dev.example.a34574",
            NAME,
        ),
    ] {
        let s = Descriptor {
            collections: &[Collection { ..c }],
            sources: &[],
        };
        let projected = !c.key_ascending();
        let links = if projected {
            ProjectedOrigin::LINKS
        } else {
            None
        };
        let canonical = install(Collection { ..c }, app, name);
        let installed = install(Collection { ..c }, other, other_name);
        let mut key = layout_key(c.id);
        key[6] = 8;
        for mode in 0..11 {
            let dirs = Directories::default();
            let mut store = store(&dirs);
            let mut cat = Some(installed.clone());
            let mut head = Some(vec![0; 8]);
            let mut layout = None;
            match mode {
                0 => {
                    cat = None;
                    head = None
                }
                1 => {
                    cat = None;
                    head = None;
                    layout = Some(vec![])
                }
                2 => cat = None,
                3 => head = None,
                4 => head = Some(vec![0; 9]),
                5 => layout = Some(vec![0]),
                6 => cat.as_mut().unwrap()[0] = 0,
                7 => cat.as_mut().unwrap()[5] ^= 1,
                8 => {
                    cat.as_mut().unwrap().pop();
                }
                9 => {
                    let mut other = Collection { ..c };
                    other.shape += 1;
                    cat = Some(install(other, app, name))
                }
                _ => (),
            }
            let mut ops = vec![];
            for (k, v) in [
                (b"O\x01\x01".to_vec(), &cat),
                (key.clone(), &head),
                (layout_key(c.id), &layout),
            ] {
                if let Some(value) = v {
                    ops.push(Operation::Put(k, value.clone()))
                }
            }
            store
                .commit(&Batch::new(ops).unwrap(), Durability::Strict)
                .unwrap();
            let mut t = descriptor(&s);
            t.extend([
                projected as u8,
                (mode == 1) as u8,
                layout.as_ref().map_or(0, |v| v.len() as u8),
            ]);
            for bytes in [
                Some(app.as_bytes()),
                Some(name.as_bytes()),
                Some(&canonical),
                cat.as_deref(),
                head.as_deref(),
            ] {
                framed(&mut t, bytes)
            }
            let mut engine = Engine::new_origin_selected(&s, store, app, name, links).unwrap();
            record(&mut t, OriginPort::head(&engine));
            record(&mut t, OriginPort::open(&mut engine, "wrong", name));
            record(&mut t, OriginPort::open(&mut engine, app, name));
            record(&mut t, OriginPort::head(&engine));
            vector("recover", &[&t]);
        }
    }
    let sources = [Source {
        id: 7,
        collections: &[ID],
    }];
    let dup = [COLLECTION, COLLECTION];
    for schema in [
        Descriptor { ..SCHEMA },
        Descriptor {
            collections: &dup,
            sources: &[],
        },
        Descriptor {
            collections: &[COLLECTION],
            sources: &sources,
        },
    ] {
        for projected in [false, true] {
            let mut t = descriptor(&schema);
            t.push(projected as u8);
            framed(&mut t, Some(APP.as_bytes()));
            framed(&mut t, Some(NAME.as_bytes()));
            let dirs = Directories::default();
            record(
                &mut t,
                Engine::new_origin_selected(
                    &schema,
                    store(&dirs),
                    APP,
                    NAME,
                    if projected {
                        ProjectedOrigin::LINKS
                    } else {
                        None
                    },
                )
                .map(|_| OriginHead::default()),
            );
            vector("admit", &[&t]);
        }
    }
}

#[allow(dead_code)]
mod probe {
    include!("../tests/origin/probe.rs");
}
fn faults() {
    use probe::{Probe, Seed, Stop};
    for fail in 0..3 {
        for side in [Stop::Before, Stop::After] {
            let dirs = Directories::default();
            let p = Probe::new(store(&dirs), Seed::None);
            p.stop_at(fail, side);
            let mut e = Engine::new_origin(&SCHEMA, p, APP, NAME).unwrap();
            let mut t = descriptor(&SCHEMA);
            t.push(fail as u8);
            framed(&mut t, Some(APP.as_bytes()));
            framed(&mut t, Some(NAME.as_bytes()));
            record(&mut t, OriginPort::open(&mut e, APP, NAME));
            record(&mut t, OriginPort::head(&e));
            record(&mut t, OriginPort::open(&mut e, APP, NAME));
            vector("recover_stop", &[&t]);
        }
    }
}

fn projection_cases() {
    use exact_collection::storage::order_key;
    use exact_collection_api::Cut;
    use probe::{Call, Probe, Seed};
    for linked in [false, true] {
        let c = if linked { PROJECTED } else { COLLECTION };
        let schema = Descriptor {
            collections: &[c],
            sources: &[],
        };
        let links = linked.then_some(ProjectedOrigin::LINKS).flatten();
        let c = &schema.collections[0];
        let rows = [row("a", "B"), row("b", "D"), row("c", "A")];
        for reverse in [false, true] {
            for limit in [0, 1, 3, 4] {
                for damage in 0..3 {
                    if damage != 0 && limit != 4 {
                        continue;
                    }
                    let dirs = Directories::default();
                    let mut engine =
                        Engine::new_origin_selected(&schema, store(&dirs), APP, NAME, links)
                            .unwrap();
                    let head = OriginPort::open(&mut engine, APP, NAME).unwrap();
                    assert!(matches!(
                        engine.edit(input(
                            1,
                            head,
                            rows.iter().cloned().map(Write::Add).collect()
                        )),
                        EditDelivery::Answer(EditReply::Committed { .. })
                    ));
                    let mut disk = engine.into_store();
                    let mut keys = rows
                        .iter()
                        .map(|r| order_key(c, &c.position(r).unwrap(), 0).unwrap())
                        .collect::<Vec<_>>();
                    keys.sort();
                    if reverse {
                        keys.reverse()
                    }
                    let first=keys[0][19..].to_vec();
                    if damage != 0 {
                        let k = keys.remove(0);
                        let op = if damage == 1 {
                            keys.insert(0, k.clone());
                            Operation::Put(k, vec![1])
                        } else {
                            Operation::Delete(k)
                        };
                        disk.commit(&Batch::new([op]).unwrap(), Durability::Strict)
                            .unwrap();
                    }
                    let mut e = Engine::new_origin_selected(
                        &schema,
                        Probe::new(disk, Seed::None),
                        APP,
                        NAME,
                        links,
                    )
                    .unwrap();
                    OriginPort::open(&mut e, APP, NAME).unwrap();
                    e.store().calls.borrow_mut().clear();
                    let from = if reverse { Cut::High } else { Cut::Low };
                    let read = e.read(&from, reverse, limit);
                    keys.truncate(limit);
                    let calls = e.store().calls.borrow();
                    let mut trace = vec![
                        linked as u8,
                        reverse as u8,
                        limit as u8,
                        damage as u8,
                        keys.len() as u8,
                    ];
                    for k in &keys {
                        framed(&mut trace, Some(k))
                    }
                    for call in calls.iter().skip(2) {
                        match call {
                            Call::Seek(_, _) => trace.push(if linked { 2 } else { 1 }),
                            Call::Gather(_) => trace.push(3),
                            _ => panic!("{call:?}"),
                        }
                    }
                    trace.push(0);
                    match read {
                        Err(OriginRefusal::Damaged) => trace.push(17),
                        Ok(window) => {
                            trace.push(0);
                            for presented in window.rows {
                                framed(
                                    &mut trace,
                                    Some(&c.position_key(&presented.at.position).unwrap()),
                                )
                            }
                        }
                        Err(e) => panic!("{e:?}"),
                    }
                    if damage==2{trace.extend(first)}
                    vector("projection_read", &[&trace]);
                }
            }
        }
    }
}

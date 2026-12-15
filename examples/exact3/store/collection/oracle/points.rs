use crate::{fixture::*, positions::catalog, vector};
use exact_store_memory::Directories;
fn descriptor(s: &Descriptor<'_>) -> Vec<u8> {
    let words = catalog(s.collections, s.sources);
    let mut t = vec![words.len() as u8];
    for w in words {
        t.extend(w.to_be_bytes())
    }
    t
}
fn blob(t: &mut Vec<u8>, b: Option<&[u8]>) {
    match b {
        None => t.push(0),
        Some(v) => {
            t.push((1 + v.len()).try_into().unwrap());
            t.extend(v)
        }
    }
}
fn loan(t: &mut Vec<u8>, input: RecordLoan) {
    t.push(input.meta.len() as u8);
    for v in input.meta {
        t.extend(v.to_be_bytes())
    }
    blob(t, Some(&input.bytes))
}
pub fn cases() {
    for a in [0, 3, 63] {
        for b in [0, 1, 93] {
            let row = Row {
                shape: 1,
                version: 1,
                fields: vec![
                    Value::Text("a".repeat(a)),
                    Value::Boolean(true),
                    Value::Bytes(vec![4; b]),
                    Value::Null,
                    Value::Unsigned(6),
                    Value::Number(1.),
                ],
            };
            let w = Writes::new(Some(0));
            let actual = match w.row_payload(&row) {
                Ok(()) => 0,
                Err(Refusal::OversizeBatch(s)) => s.actual as u8,
                _ => panic!(),
            };
            vector("point_payload", &[&[a as u8, 0, b as u8, 0, 0, 0, actual]]);
        }
    }
    let dirs = Directories::default();
    let store = crate::origin_fixture::store(&dirs);
    let mut jobs = Jobs {
        calls: Default::default(),
        now: 4,
    };
    for schema in [&SCHEMA, &APART_SCHEMA] {
        let c = &schema.collections[0];
        let s = Descriptor {
            sources: &[],
            collections: std::slice::from_ref(c),
        };
        for exists in [false, true] {
            for generation in [4, 5] {
                for kind in 0..5 {
                    let mut rows = Rows::new();
                    let base = message("k", 0.);
                    let key = primary_key(c, &key("k")).unwrap();
                    jobs.now = 4;
                    jobs.calls.set(0);
                    let mut counts = Counts::default();
                    if exists {
                        Point::put(c, &base)
                            .unwrap()
                            .apply(
                                &store,
                                &jobs,
                                1,
                                &mut rows,
                                &mut Writes::new(None),
                                &mut counts,
                            )
                            .unwrap();
                    }
                    let prev = gather(&store, &mut rows, c, &key).unwrap();
                    let old = prev
                        .as_ref()
                        .map_or_else(RecordLoan::default, RecordLoan::primary);
                    let before = prev
                        .as_ref()
                        .map(|r| order_key(c, &r.position, r.generation).unwrap())
                        .unwrap_or_default();
                    let mut row = message("k", if kind == 2 { 2. } else { 0. });
                    if kind == 3 {
                        row.fields[4] = Value::Text("changed".into())
                    }
                    if kind == 4 {
                        row.fields[3] = Value::Text("changed".into())
                    }
                    let point = if kind == 0 {
                        Point::remove(c, &crate::fixture::key("k")).unwrap()
                    } else {
                        Point::put(c, &row).unwrap()
                    };
                    let new = point
                        .put
                        .as_ref()
                        .map_or_else(RecordLoan::default, |(r, _)| RecordLoan::row(r));
                    jobs.now = generation;
                    jobs.calls.set(0);
                    let mut changes = Writes::new(None);
                    let mut counts = Counts::default();
                    if let Some((_, effect)) = point
                        .apply(&store, &jobs, 2, &mut rows, &mut changes, &mut counts)
                        .unwrap()
                    {
                        effect.add(&mut counts)
                    }
                    let effect = [
                        counts.inserted,
                        counts.edited,
                        counts.moved,
                        counts.identical,
                        counts.absent,
                        counts.removed,
                    ];
                    let after = gather(&store, &mut rows, c, &key).unwrap();
                    let mut t = descriptor(&s);
                    t.extend([generation as u8, jobs.calls.get() as u8]);
                    t.extend(effect.map(|v| v as u8));
                    loan(&mut t, old);
                    loan(&mut t, new);
                    blob(&mut t, Some(&key));
                    blob(&mut t, Some(&before));
                    let order = after
                        .as_ref()
                        .map(|r| order_key(c, &r.position, r.generation).unwrap())
                        .unwrap_or_default();
                    blob(&mut t, Some(&order));
                    let batch = changes.finish(false).unwrap();
                    t.extend([2, batch.entries().count() as u8]);
                    for (key, value) in batch.entries() {
                        blob(&mut t, Some(key));
                        blob(&mut t, value)
                    }
                    vector("point", &[&t])
                }
            }
        }
        for length in [1, 1005, 1006, 131072] {
            for invalid in 0..4 {
                let mut row = message("k", 1.);
                row.fields[1] = Value::Text("a".repeat(length));
                match invalid {
                    1 => row.fields[2] = Value::Number(f64::NAN),
                    2 => row.version += 1,
                    3 => row.fields[0] = Value::Null,
                    _ => (),
                }
                let mut t = descriptor(&s);
                let meta = RecordLoan::row(&row).meta;
                t.push(meta.len() as u8);
                for v in meta {
                    t.extend(v.to_be_bytes())
                }
                let r = c.position(&row).map_err(position_error);
                t.push(match r {
                    Ok(_) => 0,
                    Err(Refusal::WrongKey) => 4,
                    Err(Refusal::WrongNumber) => 5,
                    Err(Refusal::WrongShape) => 9,
                    _ => panic!(),
                });
                vector("point_position", &[&t])
            }
        }
    }
    for owned in [false, true] {
        for resident in [false, true] {
            let sources = if owned { SCHEMA.sources } else { &[] };
            let schema = Descriptor {
                sources,
                collections: &[Collection {
                    holding: if resident {
                        Holding::Resident
                    } else {
                        Holding::Windowed
                    },
                    ..SCHEMA.collections[0]
                }],
            };
            for (kind, edit) in [
                DeltaEdit::Put(message("a", 1.)),
                DeltaEdit::Remove(key("a")),
                DeltaEdit::Mark(exact_collection_api::Mark {
                    span: all(),
                    coverage: exact_collection_api::Coverage::Loaded,
                }),
            ]
            .into_iter()
            .enumerate()
            {
                let mut t = descriptor(&schema);
                let mut w = Writes::new(None);
                let code = match w.local_points(&schema, &store, &jobs, &[delta(edit)]) {
                    Ok(()) => kind as u8 + 1,
                    Err(Refusal::WrongCollection) => 8,
                    Err(Refusal::WrongShape) => 9,
                    other => panic!("{other:?}"),
                };
                t.extend([kind as u8 + 1, code]);
                vector("point_local", &[&t])
            }
        }
    }
    for len in [0, 1, 1011, 1012] {
        for size in [0, 1, MAX_BATCH_BYTES + 1] {
            let name = vec![1; len];
            let data = vec![2; size];
            let op = if size == 0 {
                RecordEdit::Delete { name: &name }
            } else {
                RecordEdit::Put {
                    name: &name,
                    value: &data,
                }
            };
            let mut w = Writes::new(None);
            let n = match w.source_records(4, &[op]) {
                Ok(()) => w.entries.into_iter().next().unwrap().0.len() as u32,
                Err(Refusal::WrongKey) => 4,
                Err(Refusal::OversizeBatch(_)) => 3,
                _ => panic!(),
            };
            vector(
                "point_source",
                &[
                    &(len as u32).to_be_bytes(),
                    &(size as u32).to_be_bytes(),
                    &n.to_be_bytes(),
                ],
            )
        }
    }
}

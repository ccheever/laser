use crate::{
    cp::{Checkpoint, Load},
    page_cases::PagedCollection,
    reload::*,
    vector,
};
use exact_collection_api::{Collection, Position, Refusal, Value};
use exact_store_api::Durability;
use std::collections::BTreeSet;
struct Host {
    trace: Vec<u8>,
    reply: u8,
}
impl Host {
    fn fence<T>(&self, v: T) -> Result<T, Refusal> {
        Ok(v)
    }
    fn commit(&mut self, b: &u8, d: Durability) -> Result<(), Refusal> {
        assert_eq!(d, Durability::Strict);
        self.trace.push(*b);
        let reply = self.reply % 3;
        self.reply /= 3;
        match reply {
            0 => Ok(()),
            1 => Err(Refusal::Full),
            _ => Err(Refusal::Busy),
        }
    }
}
struct Pages {
    engine: Host,
    reclaim_full: bool,
    reclaim_owed: bool,
    admitted: Admission,
}
impl Pages {
    fn reclaim(&mut self, slice: Option<(u8, Option<u8>)>) -> Result<bool, Refusal> {
        /*reclaim*/
    }
}
#[derive(Default)]
struct Marks;
struct Staged {
    next: Checkpoint,
    marks: Marks,
    writes: Option<(u64, bool)>,
    retires: bool,
}
struct Attempt<'a> {
    owner: &'a Pages,
    head: u64,
    staged: Option<Staged>,
}
impl Attempt<'_> {
    fn stage(&self, load: Load, next: Checkpoint) -> Result<Staged, Refusal> {
        /*attempt*/
        Ok(Staged {
            next,
            marks: Marks,
            writes: Some((seq, fresh)),
            retires: retired.iter().any(Option::is_some),
        })
    }
    fn commit(self, token: Option<String>, dst: &mut Vec<u8>) -> Result<(), Refusal> {
        /*commit*/
        dst.extend(seq.to_be_bytes());
        dst.extend(layout);
        Ok(())
    }
}
struct Prior {
    position: Position,
}
fn rank(old: Option<Prior>, next: &mut Checkpoint) -> Result<u64, Refusal> {
    /*rank*/
    Ok(rank)
}
pub fn cases() {
    for full in [false, true] {
        for owed in [false, true] {
            for mode in 0..3 {
                for reply in 0..9 {
                    let mut p = Pages {
                        engine: Host {
                            trace: vec![],
                            reply,
                        },
                        reclaim_owed: owed,
                        reclaim_full: full,
                        admitted: Admission {
                            collection: &schema(Order::Apart).collections[0],
                            source: SOURCE,
                        },
                    };
                    let code = match p.reclaim((mode != 0).then_some((1, (mode == 2).then_some(2))))
                    {
                        Ok(true) => 3,
                        Ok(false) => 4,
                        Err(Refusal::Busy | Refusal::Full) => 5,
                        r => panic!("{r:?}"),
                    };
                    vector(
                        "page_gc",
                        &[
                            &[
                                full as u8,
                                owed as u8,
                                mode,
                                reply,
                                code,
                                p.reclaim_owed as u8,
                                p.reclaim_full as u8,
                            ],
                            &p.engine.trace,
                        ],
                    )
                }
            }
        }
    }
    for (tag, order) in [
        vec![],
        vec![Value::Unsigned(u64::MAX)],
        vec![Value::Boolean(false)],
    ]
    .into_iter()
    .enumerate()
    {
        for offset in [0u32, 7, u32::MAX - 1, u32::MAX] {
            let mut data = Checkpoint::new(1, 1, false, [0; 32]).write();
            data[13..17].copy_from_slice(&offset.to_be_bytes());
            let mut next = Checkpoint::read(&data).unwrap();
            let prior = Prior {
                position: Position {
                    order: order.clone(),
                    key: vec![],
                },
            };
            let (code, v) = match rank(Some(prior), &mut next) {
                Ok(v) => (if tag == 0 { 2 } else { 1 }, v),
                Err(Refusal::DamagedStore) => (3, 0),
                Err(Refusal::Exhausted) => (4, 0),
                Err(e) => panic!("{e:?}"),
            };
            vector(
                "page_rank",
                &[
                    &[tag as u8, code],
                    &offset.to_be_bytes(),
                    &v.to_be_bytes(),
                    &next.write()[13..17],
                ],
            )
        }
    }
    let _schema = schema(Order::Apart);
    let p = Pages {
        engine: Host {
            trace: vec![],
            reply: 0,
        },
        reclaim_owed: false,
        reclaim_full: false,
        admitted: Admission {
            collection: &schema(Order::Apart).collections[0],
            source: SOURCE,
        },
    };
    for head in [0, 7, u64::MAX] {
        for kind in 1..=4 {
            for page in [1, 2] {
                for more in [false, true] {
                    let mut next = Checkpoint::new(1, page, more, [12; 32]);
                    if kind == 2 {
                        let mut data = next.write();
                        data[0] = 3;
                        data[8] = 2;
                        data.extend(3u32.to_be_bytes());
                        data.extend((if more { 4u32 } else { 0 }).to_be_bytes());
                        next = Checkpoint::read(&data).unwrap();
                    }
                    for token in [false, true] {
                        let mut a = Attempt {
                            owner: &p,
                            head,
                            staged: None,
                        };
                        let mut t = head.to_be_bytes().to_vec();
                        t.extend([kind, more as u8, token as u8, next.write().len() as u8]);
                        t.extend(next.write());
                        if kind != 4 {
                            let load = match kind {
                                1 => Load::First,
                                2 => Load::Reload {
                                    retired: [Some(1), None],
                                },
                                _ => Load::Retry,
                            };
                            match a.stage(load, next) {
                                Err(Refusal::Exhausted) => {
                                    t.push(3);
                                    vector("page_write", &[&t]);
                                    continue;
                                }
                                Err(e) => panic!("{e:?}"),
                                Ok(s) => {
                                    if let Some((seq, fresh)) = s.writes {
                                        t.extend([
                                            1,
                                            fresh as u8,
                                            next.target() as u8,
                                            (next.target() != 0 && next.next) as u8,
                                            s.retires as u8,
                                        ]);
                                        t.extend(seq.to_be_bytes());
                                    } else {
                                        t.push(2)
                                    }
                                    a.staged = Some(s)
                                }
                            }
                        }
                        let mut out = vec![];
                        let code = match a.commit(token.then(String::new), &mut out) {
                            Ok(()) if out.is_empty() => 2,
                            Ok(()) => 4,
                            Err(Refusal::WrongPage) => 1,
                            Err(e) => panic!("{e:?}"),
                        };
                        t.push(code);
                        t.extend(out);
                        vector("page_write", &[&t]);
                    }
                }
            }
        }
    }
    let mut seen = BTreeSet::new();
    let mut bytes = vec![];
    for i in 0..120u32 {
        let k = (i * 31 % 79).to_be_bytes();
        let insert = i % 4 != 0;
        let code = if insert && seen.insert(k) {
            2
        } else {
            seen.contains(&k) as u8
        };
        bytes.extend([insert as u8, code]);
        bytes.extend(k)
    }
    vector("seen", &[&bytes]);
}
#[derive(Clone, Copy)]
struct Admission {
    collection: &'static Collection<'static>,
    source: u32,
}

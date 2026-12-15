mod schema {
    include!(env!("SCHEMA"));
}
mod source {
    include!(env!("SOURCE"));
}
mod view {
    include!(env!("VIEW"));
}
mod queue {
    pub use exact_collection_host::queue::*;
}

use exact_collection_api::*;
use exact_store_api::StoreDirectory;
use exact_store_memory::{Directories, Memory};
use schema::SCHEMA;
use source::{Commit, Source, SourceStore};
use view::ViewPort;
impl SourceStore for Memory {
    fn take_commit(&self) -> Commit {
        Commit::None
    }
}

fn main() {
    applies();
    let c = &SCHEMA.collections[0];
    let mut spec = vec![
        SCHEMA.collections.len() as u32,
        c.id,
        c.holding as u32,
        c.shape as u32,
        c.version as u32,
        c.prefix_len as u32,
        c.fields.len() as u32,
    ];
    for f in c.fields {
        spec.extend([
            f.number as u32,
            f.scalar as u32 + 1,
            f.nullable as u32,
            f.apart.is_some() as u32,
        ]);
    }
    spec.push(c.primary.len() as u32);
    spec.extend(c.primary.iter().map(|&v| v as u32));
    spec.push(c.order.len() as u32);
    for o in c.order {
        spec.extend([o.field as u32, o.descending as u32]);
    }
    spec.push(SCHEMA.sources.len() as u32);
    for s in SCHEMA.sources {
        spec.extend([s.id, s.collections.len() as u32]);
        spec.extend(s.collections);
    }
    println!("{spec:?}");
    let sources = [exact_collection_api::Source {
        id: 1,
        collections: &[999],
    }];
    let bad = Descriptor {
        sources: &sources,
        collections: SCHEMA.collections,
    };
    SCHEMA.validate().unwrap();
    println!("{:?}", bad.validate().unwrap_err().to_string());
    for r in [
        ApplyReply::Repeated(0x0123456789abcdef),
        ApplyReply::Refused(Refusal::Busy),
        ApplyReply::Refused(Refusal::HostFailure),
        ApplyReply::Refused(Refusal::OversizeBatch(Size {
            actual: 1048577,
            limit: 1048576,
        })),
    ] {
        println!("{:?}", encode(&SCHEMA, &r).unwrap());
    }
    let mut src = Source::open(Directories::default().open("q".as_ref(), 1).unwrap()).unwrap();
    let oversize = Refusal::OversizeDemand(DemandSize {
        size: Size {
            actual: 100,
            limit: 50,
        },
        before: 12,
        after: 17,
    });
    println!("{:?}", encode(&SCHEMA, &oversize).unwrap());
    let mut view = ViewPort::default();
    let id = 1u32.to_be_bytes();
    let head = 5u64.to_be_bytes();
    let demand = Demand {
        collection: 1,
        prefix: vec![],
        anchor: Anchor::Start,
        before: 1,
        after: 2,
        velocity_rows_per_second: 12.0,
    };
    let d = encode(&SCHEMA, &demand).unwrap();
    let join = |a: &[u8], b: &[u8]| [a, b].concat();
    let mut coverage = join(&id, &[0; 6]);
    let mut span = join(&id, &[0, 0, 0, 0, 0, 3]);
    coverage.push(1);
    span.push(0);
    for (op, b) in [
        (0, vec![]),
        (0, join(&id, &[1])),
        (1, id.to_vec()),
        (1, join(&id, &[0; 5])),
        (4, vec![]),
        (4, coverage),
        (5, vec![]),
        (5, span),
        (6, vec![]),
        (7, vec![]),
        (8, vec![0]),
        (9, vec![0; 9]),
        (10, vec![0; 8]),
        (10, vec![0; 17]),
        (12, join(&[0; 8], &d)),
        (12, join(&head, &d)),
        (12, join(&head, &d)),
        (8, join(&1u64.to_be_bytes(), &d)),
        (15, vec![]),
        (10, join(&1u64.to_be_bytes(), &1u64.to_be_bytes())),
        (11, vec![0; 8]),
        (11, 6u64.to_be_bytes().into()),
        (11, head.into()),
        (11, head.into()),
        (15, vec![]),
        (7, d),
        (9, 2u64.to_be_bytes().into()),
    ] {
        let r = match op {
            0 | 1 => src.read(op, &b).map(Some),
            4 => src.coverage(&b).map(Some),
            5 => src.begin_page(17, &b).map(Some),
            6 => src.cancel_page(17, &b).map(|_| None),
            15 => view.take(src.engine()),
            _ => view.read(src.engine(), 17, op, &b),
        };
        let reason = r.as_ref().err().copied().unwrap_or("");
        let tag = r.as_ref().ok().and_then(|b| b.as_ref()).map_or(0, |x| x[1]);
        let bytes = r
            .as_ref()
            .ok()
            .and_then(|b| b.as_deref())
            .unwrap_or_default();
        println!("[{op},{b:?},{reason:?},{tag},{},{bytes:?}]", view.lease());
    }
    // A real receipt with the lease on either side of the high-byte boundary.
    let mut receipt = src.engine().open_for(17, demand).unwrap();
    for lease in [(1u64 << 56) - 1, 1u64 << 56, u64::MAX] {
        receipt.lease = lease;
        let reply = encode(&SCHEMA, &receipt).unwrap();
        println!("[{lease},{reply:?}]");
    }
    let row = Row {
        shape: 1,
        version: 1,
        fields: vec![Value::Unsigned(9), Value::Bytes(vec![55, 0])],
    };
    let mut fields = Vec::new();
    row.fields.write(&mut fields).unwrap();
    let mut lookup = id.to_vec();
    vec![Value::Unsigned(9)].write(&mut lookup).unwrap();
    let mut question = id.to_vec();
    Vec::<Value>::new().write(&mut question).unwrap();
    Cut::Low.write(&mut question).unwrap();
    true.write(&mut question).unwrap();
    let absent = src.read(1, &lookup).unwrap();
    let hole = src.coverage(&question).unwrap();
    let mut loaded = Vec::new();
    Coverage::Loaded.write(&mut loaded).unwrap();
    let batch = Batch {
        source: 1,
        seq: 1,
        state: SourceState::Keep,
        durability: Durability::Strict,
        deltas: vec![Delta {
            collection: 1,
            edit: DeltaEdit::Put(row),
        }],
    };
    let data = encode(&SCHEMA, &batch).unwrap();
    assert!(matches!(
        src.apply(17, &data, false, &mut false),
        queue::Applied::Answer { reply: Ok(_), .. }
    ));
    let found = src.read(1, &lookup).unwrap();
    let resume = src.read(0, &id).unwrap();
    let (more, committed) = src.reclaim();
    more.unwrap();
    src.end_grant(17);
    println!("[{fields:?},{absent:?},{found:?},{hole:?},{loaded:?},{committed},{resume:?}]");
}

struct Fault(Memory, u32, std::cell::Cell<Commit>);
impl SourceStore for Fault {
    fn take_commit(&self) -> Commit {
        self.2.take()
    }
}
impl exact_store_api::Store for Fault {
    fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>, exact_store_api::Refusal> {
        self.0.get(key)
    }
    fn get_many(&self, keys: &[&[u8]]) -> Result<Vec<Option<Vec<u8>>>, exact_store_api::Refusal> {
        self.0.get_many(keys)
    }
    fn range(
        &self,
        range: exact_store_api::Range<'_>,
        visit: &mut dyn FnMut(&[u8], &[u8]) -> bool,
    ) -> Result<(), exact_store_api::Refusal> {
        self.0.range(range, visit)
    }
    fn commit(
        &mut self,
        b: &exact_store_api::Batch,
        d: exact_store_api::Durability,
    ) -> Result<(), exact_store_api::Refusal> {
        use exact_store_api::Refusal as E;
        match self.1 {
            1 => Err(E::Busy),
            2 => Err(E::HostFailure("fixture".into())),
            3 => {
                self.2.set(Commit::Oversize(Size {
                    actual: 1048577,
                    limit: 1048576,
                }));
                Err(E::BatchOutOfBounds)
            }
            _ => {
                let p = source::batch_price(b, &self.2)?;
                self.0.commit(b, d)?;
                self.2.set(Commit::Accepted(p.packet));
                Ok(())
            }
        }
    }
    fn maintain(&mut self) -> Result<bool, exact_store_api::Refusal> {
        self.0.maintain()
    }
    fn space(&self) -> Result<exact_store_api::Space, exact_store_api::Refusal> {
        self.0.space()
    }
}
fn applies() {
    use queue::Applied;
    for mode in 0..7 {
        let mut src = Source::open(Fault(
            Directories::default().open("q".as_ref(), 1).unwrap(),
            mode,
            Default::default(),
        ))
        .unwrap();
        let mut batch = Batch {
            source: 1,
            seq: 1,
            state: SourceState::Keep,
            durability: Durability::Strict,
            deltas: vec![],
        };
        let mut uncertain = false;
        if mode == 4 || mode == 5 {
            let init = encode(&SCHEMA, &batch).unwrap();
            assert!(matches!(
                src.apply(17, &init, false, &mut uncertain),
                Applied::Answer {
                    packet: Some(_),
                    ..
                }
            ));
            batch.deltas.push(Delta {
                collection: 1,
                edit: DeltaEdit::Remove(vec![Value::Text("x".into())]),
            });
        }
        let mut data = vec![1, Batch::TAG];
        batch.write(&mut data).unwrap();
        if mode == 5 {
            data.push(0)
        }
        let light = mode == 6;
        let (tag, reply) = match src.apply(17, &data, light, &mut uncertain) {
            Applied::Answer {
                reply: Ok(b),
                packet: p,
            } => (
                if p.is_some() {
                    21
                } else if uncertain {
                    20
                } else if b[2] == 1 {
                    22
                } else {
                    19
                },
                b,
            ),
            Applied::Answer { reply: Err(_), .. } => (32, vec![]),
            Applied::Busy(b) => (18, b.unwrap()),
            Applied::Deferred => (17, vec![]),
        };
        println!("[{mode},{data:?},{light},{tag},{reply:?}]");
    }
}

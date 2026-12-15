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
        (11, vec![0; 8]),
        (11, 6u64.to_be_bytes().into()),
        (11, head.into()),
        (11, head.into()),
    ] {
        let r = match op {
            0 | 1 => src.read(op, &b).map(Some),
            4 => src.coverage(&b).map(Some),
            5 => src.begin_page(17, &b).map(Some),
            6 => src.cancel_page(17, &b).map(|_| None),
            _ => view.read(src.engine(), 17, op, &b),
        };
        let reason = r.as_ref().err().copied().unwrap_or("");
        let tag = r.as_ref().ok().and_then(|b| b.as_ref()).map_or(0, |x| x[1]);
        println!("[{op},{b:?},{reason:?},{tag},{}]", view.lease());
    }
}

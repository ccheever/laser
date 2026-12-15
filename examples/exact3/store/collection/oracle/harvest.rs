#[allow(dead_code)]
#[path = "../tests/model/fixture.rs"]
mod fixture;
#[allow(dead_code)]
#[path = "../tests/reload/fixture.rs"]
mod reload;
// Compile the pinned private module unchanged for access to its private port.
#[allow(dead_code)]
#[path = "../src/served_page/checkpoint.rs"]
mod cp;
use exact_collection::storage::*;
use exact_collection_api::{Refusal, Wire};
use std::collections::BTreeSet;

fn vector(name: &str, fields: &[&[u8]]) {
    print!("{name} ");
    for field in fields {
        for b in *field {
            print!("{b:02x}");
        }
    }
    println!();
}
#[allow(dead_code)]
mod private {
    include!("private.inc");
}
mod jobs {
    include!("job.inc");
}
mod reclaim {pub struct Jobs{pub calls:std::cell::Cell<u32>,pub now:u64}}
mod coverage {
    pub(crate) fn at_row(_: &impl exact_store_api::Store, jobs:&crate::reclaim::Jobs,_:&exact_collection_api::Collection<'_>,_:&exact_collection_api::Position)->Result<u64,exact_collection_api::Refusal>{
        let n=jobs.calls.get();jobs.calls.set(n+1);
        Ok(if n==0{jobs.now}else{9})
    }
    pub(crate) use super::private::{number, split_version};
    pub(crate) use super::{spans::Spans, SpanKeys};
}
fn main() {
    reader::cases();
    run_cases::cases();
    engine_cases::cases();
    lease::cases();
    notice::cases();
    reap::cases();
    marks::cases();
    points::cases();
    batch_cases::cases();
    commands();
    records::cases();
    records::frames();
    positions::cases();
    positions::wire_cases();
    visits::cases();
    layout_cases::cases();
    recovery::cases();
    stage::cases();
    page_cases::cases();
    page_ops::cases();
    page_session::cases();
    probe::cases();
    tickets::cases();
    private::changes();
    private::more();
    private::decisions();
    jobs::cases();
    jobs::index_cases();
    space_cases();
    visible_spaces();
    private::harvest();
    intervals();
    let mut ids = BTreeSet::from([0, 1, 255, 256, 65535, 65536, 0x80000000, u32::MAX]);
    for schema in [
        &fixture::SCHEMA,
        &fixture::APART_SCHEMA,
        &fixture::MIXED_SCHEMA,
        &fixture::MIXED_APART_SCHEMA,
    ] {
        ids.extend(schema.collections.iter().map(|c| c.id));
    }
    let mut x = 0xd391u32;
    for _ in 0..48 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        ids.insert(x);
    }
    for id in ids {
        vector(
            "key",
            &[
                &id.to_be_bytes(),
                &collection_prefix(id),
                &head_key(id),
                &state_key(id),
                &exact_collection::layout::layout_key(id),
            ],
        );
    }
    for order in reload::ORDERS {
        let c = &reload::schema(order).collections[0];
        vector(
            "declaration",
            &[
                &[
                    u8::from(c.fields[1].apart.is_some()),
                    c.order[0].field as u8,
                ],
                &cp::declaration(c),
            ],
        );
    }
    let mut hashes = Vec::new();
    for rows in reload::paged(0..12, 4, "a")
        .into_iter()
        .chain(reload::paged((6..18).rev(), 4, "b"))
        .chain([vec![], vec![fixture::message("a", 1.0)]])
    {
        let mut bytes = vec![];
        for row in &rows {
            row.write(&mut bytes).unwrap();
        }
        let hash = cp::digest(&rows).unwrap();
        vector("digest", &[&hash, &bytes]);
        hashes.push(hash);
    }
    let mut prior = None;
    for &(id, page, more, h, ack, keep) in &[
        (2, 1, true, 0, false, false),
        (1, 1, true, 0, false, true),
        (2, 1, true, 3, false, false),
        (1, 1, true, 0, false, false),
        (1, 2, true, 1, false, true),
        (1, 3, false, 2, false, true),
        (1, 1, true, 3, false, false),
        (1, 4, true, 3, false, false),
        (3, 1, true, 3, false, false),
        (2, 2, true, 3, false, false),
        (2, 1, true, 3, false, true),
        (2, 1, true, 3, false, true),
        (2, 1, true, 4, false, true),
        (2, 2, true, 4, false, true),
        (2, 1, true, 4, true, true),
        (3, 2, true, 3, false, false),
        (4, 1, true, 3, false, false),
        (1, 1, true, 3, false, false),
        (3, 1, true, 3, false, true),
        (3, 2, false, 4, false, true),
        (3, 2, false, 4, false, true),
        (4, 1, false, 0, false, true),
        (5, 1, true, 1, false, true),
        (6, 1, false, 2, false, true),
    ] {
        let mut next = cp::Checkpoint::new(id, page, more, hashes[h]);
        let result = start(prior, &mut next, ack);
        if keep {
            if result != 3 {
                for _ in 0..4 {
                    next.take_rank().unwrap();
                }
            }
            prior = Some(next);
        }
    }
    for (id, page, offset, active, staging, more) in [
        (1u64, u32::MAX, u32::MAX, 0u32, 0u32, true),
        (2, 1, 2, 0, u32::MAX - 1, true),
        (u64::MAX, 1, 2, 10, 0, false),
    ] {
        let mut bytes = cp::Checkpoint::new(id, page, more, [7; 32]).write();
        bytes[13..17].copy_from_slice(&offset.to_be_bytes());
        if id > 1 {
            bytes[0] = 3;
            bytes.extend(active.to_be_bytes());
            bytes.extend(staging.to_be_bytes());
        }
        let mut p = cp::Checkpoint::read(&bytes).unwrap();
        let rank = p.take_rank().unwrap_or(u64::MAX);
        vector("rank", &[&offset.to_be_bytes(), &rank.to_be_bytes()]);
        for i in 0..=bytes.len() {
            let mut bad = bytes.clone();
            if i < bytes.len() {
                bad[i] ^= 0xff;
            } else {
                bad.pop();
            }
            vector("read", &[&[cp::Checkpoint::read(&bad).is_ok() as u8], &bad]);
        }
        for (next, page) in [(id, 0), (id, 1), (id.wrapping_add(1), 1)] {
            start(
                Some(p),
                &mut cp::Checkpoint::new(next, page, false, [0; 32]),
                false,
            );
        }
    }
}

fn start(prior: Option<cp::Checkpoint>, next: &mut cp::Checkpoint, ack: bool) -> u8 {
    let earlier = next.staged_earlier(prior).unwrap_or(0);
    let prior_bytes = prior.map(|v| v.write()).unwrap_or_default();
    let proposal = next.write();
    let mut retired = [None; 2];
    let result = match next.start(prior, ack) {
        Ok(cp::Load::First) => 1,
        Ok(cp::Load::Reload { retired: r }) => {
            retired = r;
            2
        }
        Ok(cp::Load::Retry) => 3,
        Err(Refusal::StatePrecondition) => 4,
        Err(Refusal::Exhausted) => 5,
        _ => panic!(),
    };
    let [a, b] = retired.map(|v| v.map_or(1u64 << 32, u64::from).to_be_bytes());
    vector(
        "start",
        &[
            &[result, ack as u8, prior_bytes.len() as u8],
            &earlier.to_be_bytes(),
            &a,
            &b,
            &next.target().to_be_bytes(),
            &next.receipt(),
            &proposal,
            &prior_bytes,
            &next.write(),
        ],
    );
    result
}

#[derive(Clone)]
pub(crate) struct SpanKeys {
    prefix: Vec<u8>,
    lo: Vec<u8>,
    hi: Vec<u8>,
}
#[path = "../src/coverage/spans.rs"]
mod spans;
fn intervals() {
    use exact_collection_api::Cut;
    let c = fixture::SCHEMA.collection(fixture::MESSAGES).unwrap();
    let prefix = fixture::all().prefix;
    let key = |id, n| c.position(&fixture::message(id, n)).unwrap();
    let cuts = [
        Cut::Low,
        Cut::Before(key("a", 1.)),
        Cut::Before(key("b\0", 2.)),
        Cut::After(key("b\0", 2.)),
        Cut::Before(key("c", 3.)),
        Cut::High,
    ]
    .map(|v| c.cut_key(&prefix, &v).unwrap());
    let mut set = spans::Spans::default();
    let mut x = 0x341u32;
    for i in 0..128 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let first = (x % 5) as usize;
        let end = first + 1 + ((x >> 5) as usize % (5 - first));
        let mut p = c.prefix_key(&prefix).unwrap();
        if i >= 20 {
            p.push(((x >> 17) % 9) as u8);
        }
        let span = SpanKeys {
            prefix: p,
            lo: cuts[first].clone(),
            hi: cuts[end].clone(),
        };
        let add = i % 4 == 0;
        if add {
            set.add(&span);
        }
        let query = if i % 2 == 0 { &span.lo } else { &span.hi };
        let answer = [
            add as u8,
            set.intersects(&span) as u8,
            set.contains(&span.prefix, query) as u8,
            (i % 2) as u8,
            span.prefix.len() as u8,
            span.lo.len() as u8,
        ];
        vector("span", &[&answer, &span.prefix, &span.lo, &span.hi]);
    }
}

mod storage {
    pub(crate) use crate::original::{family_key,marker,order_key,primary_key,named_record_key,read_primary,PrimaryRecord};
    pub use exact_collection::storage::collection_prefix;
}
use exact_collection_api::store_refusal;
#[allow(dead_code)]
#[path = "../src/served_page/space.rs"]
mod space;
fn space_cases() {
    use exact_store_api::{Bound, Range, Store};
    let id = 7;
    let own = |family: u8| [collection_prefix(id).as_slice(), &[family]].concat();
    let keys = [
        None,
        Some(collection_prefix(id).to_vec()),
        Some(own(1)),
        Some(own(6)),
        Some(own(7)),
        Some(own(11)),
        Some(vec![0xff]),
    ];
    for g in [0, 1, 2] {
        let log = reload::Log::new(reload::Order::Served, reload::Seed::None);
        let view = space::Spaces::new(log, id);
        view.show(g);
        for a in &keys {
            for b in &keys {
                let range = Range {
                    lo: a.as_deref().map_or(Bound::Unbounded, Bound::Included),
                    hi: b.as_deref().map_or(Bound::Unbounded, Bound::Excluded),
                    reverse: false,
                    limit: 10,
                };
                if a.is_some() && b.is_some() && a > b {
                    continue;
                }
                let ok = view.range(range, &mut |_, _| true).is_ok();
                let lo = a.as_deref().unwrap_or_default();
                let hi = b.as_deref().unwrap_or_default();
                vector("bounds", &[&[g as u8, ok as u8, lo.len() as u8], lo, hi]);
            }
        }
        vector(
            "space",
            &[
                &[g as u8],
                &space::job_key(id, g),
                &space::receipt_key(id, g, 123),
                &space::physical(id, g, own(1)),
            ],
        );
    }
    for g in [0u32, 2] {
        for n in [0u32, 1, 2, 300, 1001] {
            let mut entries = reload::Entries::new();
            entries.insert(space::job_key(id, g), vec![]);
            for i in 0..n {
                let mut key = own(1);
                key.extend(i.to_be_bytes());
                entries.insert(space::physical(id, g, key), vec![]);
            }
            let log = reload::Log::from_entries(reload::Order::Served, reload::Seed::None, entries);
            for limit in [1, 44, 45, 54, 55, 4096, 65535] {
                for delete_only in [false, true] {
                    let mut row = vec![g as u8, delete_only as u8];
                    row.extend(n.to_be_bytes());
                    row.extend((limit as u32).to_be_bytes());
                    let (code, count, part, actual) =
                        match space::slice(&log, id, [1, 1], limit, delete_only) {
                            Ok(Some((batch, part))) => {
                                let count = batch.entries().count() - 1;
                                let code = if count < n as usize { 2 } else { 1 };
                                (code, count, part.map_or(0, |p| p.entries().count()), 0)
                            }
                            Err(Refusal::OversizeBatch(s)) => (3, 0, 0, s.actual),
                            result => panic!("{result:?}"),
                        };
                    row.push(code);
                    for v in [count as u32, part as u32, actual as u32] {
                        row.extend(v.to_be_bytes());
                    }
                    vector("slice", &[&row]);
                }
            }
        }
    }
}
#[allow(dead_code, unused_imports)]
#[path = "../tests/model/durable.rs"]
mod durable;
fn commands() {
    use durable::*;
    use exact_collection::Engine;
    use exact_collection_api::{ApplyReply, DeltaEdit, Durability};
    use exact_store_api::{Operation, Refusal as Error, Store, StoreDirectory};
    use exact_store_memory::Directories;
    use fixture::*;
    use std::path::Path;
    for h in [0u64, 7, u64::MAX - 1, u64::MAX] {
        for seq in [0, 1, 2, 7, 8, 10, u64::MAX] {
            for strict in [true, false] {
                for mixed in [false, true] {
                    let mut store = Directories::default().open(Path::new("seq"), 1).unwrap();
                    let batch_head = exact_store_api::Batch::new([Operation::Put(
                        head_key(CHAT),
                        h.to_be_bytes().to_vec(),
                    )])
                    .unwrap();
                    store
                        .commit(&batch_head, exact_store_api::Durability::Strict)
                        .unwrap();
                    let mut engine = Engine::new(&SCHEMA, store).unwrap();
                    let mut input = batch(seq, []);
                    if !strict {
                        input.durability = Durability::Relaxed;
                    }
                    let local = [delta(DeltaEdit::Remove(key("x")))];
                    let reply = engine.source_grant_for(CHAT, 1).apply_with_local(
                        &input,
                        &[],
                        if mixed { &local } else { &[] },
                    );
                    let (code, n) = match reply {
                        ApplyReply::Repeated(head) => (1, head),
                        ApplyReply::Refused(Refusal::Gap(g)) => (2, g),
                        ApplyReply::Refused(Refusal::StrictRequired) => (3, seq),
                        ApplyReply::Accepted(a) => (4, a.seq),
                        ApplyReply::Refused(Refusal::WrongCollection) if mixed => (4, seq),
                        error => panic!("{error:?}"),
                    };
                    vector(
                        "delivery",
                        &[
                            &[strict as u8, mixed as u8, code],
                            &h.to_be_bytes(),
                            &seq.to_be_bytes(),
                            &n.to_be_bytes(),
                        ],
                    );
                }
            }
        }
    }
    for owed in [false, true] {
        for strict in [false, true] {
            for code in 0..4 {
                let store = Directories::default()
                    .open(Path::new("commit-maintenance"), 1)
                    .unwrap();
                let mut engine = Engine::new(&SCHEMA, FaultStore::new(store)).unwrap();
                if !owed {
                    while engine.maintain().unwrap() {}
                }
                let mut input = batch(1, []);
                if !strict {
                    input.durability = Durability::Relaxed;
                }
                engine.store().fault.set(match code {
                    0 => Fault::None,
                    1 => Fault::Refuse(Error::Busy),
                    2 => Fault::Refuse(Error::HostFailure("seed".into())),
                    _ => Fault::Refuse(Error::Full),
                });
                let _ = engine.source_grant(0).apply(&input);
                let flags = match engine.resume(CHAT) {
                    Ok(v) => v.durable as u8,
                    Err(Refusal::LostAuthority) => 4,
                    _ => panic!(),
                } | ((engine.maintenance_owed() as u8) << 1);
                vector("committed", &[&[owed as u8, strict as u8, code, flags]]);
            }
        }
    }
}
fn invariant(s: &str) -> ! {
    panic!("{s}")
}
mod tickets {
    include!("tickets.inc");
}
#[allow(dead_code)]
mod probe {
    include!("probe.inc");
}
fn visible_spaces() {
    use exact_store_api::{Bound, Range, Store};
    let id = 7;
    let logical = [&collection_prefix(id)[..], &[1, b'k']].concat();
    let hi = [&collection_prefix(id)[..], &[7]].concat();
    let mut entries = reload::Entries::new();
    for space in [0, 1, 2] {
        let physical = space::physical(id, space, logical.clone());
        entries.insert(physical, vec![space as u8]);
    }
    let log = reload::Log::from_entries(reload::Order::Served, reload::Seed::None, entries);
    let view = space::Spaces::new(log, id);
    for g in [0, 1, 2] {
        view.show(g);
        for within in [0, 1, 2] {
            let mut seen = vec![];
            view.within(within, |v| {
                v.range(
                    Range {
                        lo: Bound::Included(&logical),
                        hi: Bound::Excluded(&hi),
                        reverse: false,
                        limit: 10,
                    },
                    &mut |k, value| {
                        seen.extend_from_slice(k);
                        seen.extend_from_slice(value);
                        true
                    },
                )
                .unwrap()
            });
            let after = view.get(&logical).unwrap().unwrap();
            let key = space::physical(id, within, logical.clone());
            vector("visible", &[&[g as u8, within as u8], &after, &seen, &key]);
        }
    }
    for space in [0, 1, 2] {
        let key = space::physical(id, space, logical.clone());
        let job = space::job_key(id, space);
        for cursor in [vec![], key.clone(), vec![255]] {
            let mut entries = reload::Entries::new();
            entries.insert(key.clone(), vec![1]);
            entries.insert(job.clone(), cursor.clone());
            let log = reload::Log::from_entries(reload::Order::Served, reload::Seed::None, entries);
            let (code, deletes) = match space::slice(&log, id, [1, 1], 512, false) {
                Err(Refusal::DamagedStore) => (3, 0),
                Ok(Some((batch, _))) => (2, batch.entries().count() - 1),
                _ => panic!(),
            };
            vector(
                "space_scan",
                &[
                    &[code, deletes as u8, cursor.len() as u8],
                    &job,
                    &cursor,
                    &key,
                ],
            );
        }
    }
}
mod records {
    include!("primary.inc");
}
#[allow(dead_code)]
#[path = "../src/storage.rs"]
mod original;
#[allow(dead_code)]
mod positions {
    include!("positions.inc");
}
#[allow(dead_code)] mod visits{include!("visits.inc");}
#[path="../src/layout.rs"] mod layouts;
mod layout_cases {include!("layout.inc");}
#[allow(dead_code)]
#[path="../tests/origin/fixture.rs"] mod origin_fixture;
mod recovery{include!("recovery.inc");}
mod stage {include!("stage.inc");}
mod page_cases {include!("page.inc");}
mod page_ops {include!("ops.inc");}
mod page_session {include!("session.inc");}

mod points {include!("points.inc");}
mod batch_cases {include!("batch.inc");}
mod marks{include!("marks.inc");}
mod reap{include!("reap.inc");}
mod notice{include!("notice.inc");}
mod lease{include!("lease.inc");}
mod reader{include!("reader.inc");}
mod run_cases { include!("run.inc"); }
mod engine_cases{include!("engine_cases.inc");}

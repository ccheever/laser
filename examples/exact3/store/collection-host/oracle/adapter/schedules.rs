extern crate exact_collection_host as stock;
mod schema {
    include!(env!("SCHEMA"));
}
mod consumer {
    include!(env!("CONSUMER"));
}
#[cfg(adapted)]
mod k {
    include!(env!("K_SOURCE"));
}
#[cfg(adapted)]
mod queue;
#[cfg(adapted)]
mod source;
#[cfg(adapted)]
mod view;
#[cfg(not(adapted))]
mod queue {
    pub use stock::queue::*;
}
#[cfg(not(adapted))]
mod source {
    include!(env!("SOURCE"));
}
#[cfg(not(adapted))]
mod view {
    include!(env!("VIEW"));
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

fn blob<'a>(input: &mut &'a [u8]) -> Option<&'a [u8]> {
    let n = u32::read(input).unwrap();
    if n == u32::MAX {
        return None;
    }
    let (b, rest) = input.split_at(n as usize);
    *input = rest;
    Some(b)
}

fn main() {
    let contents = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut input = contents.as_slice();
    let mut total = 0;
    while !input.is_empty() {
        let mut src = Source::open(Directories::default().open("q".as_ref(), 1).unwrap()).unwrap();
        let mut view = ViewPort::default();
        let mut grant = 17;
        let mut arrivals = std::collections::VecDeque::new();
        let mut demand = None;
        let mut frames = std::collections::BTreeMap::new();
        let mut current = consumer::Consumer::default();
        let steps = u32::read(&mut input).unwrap();
        for index in 0..steps {
            let op = std::str::from_utf8(blob(&mut input).unwrap()).unwrap();
            let b = blob(&mut input).unwrap();
            let expected = blob(&mut input);
            total += 1;
            let with_id = [&1u32.to_be_bytes()[..], b].concat();
            let lease = view.lease();
            let with_lease = [&lease.to_be_bytes()[..], b].concat();
            let actual = match op {
                "resume" => Some(src.read(0, &with_id).unwrap()),
                "lookup" => Some(src.read(1, &with_id).unwrap()),
                "coverage" => Some(src.coverage(&with_id).unwrap()),
                "begin_page" => Some(src.begin_page(grant, &with_id).unwrap()),
                "cancel_page" => {
                    src.cancel_page(grant, b).unwrap();
                    None
                }
                "apply" => {
                    let queue::Applied::Answer { reply, .. } =
                        src.apply(grant, b, false, &mut false)
                    else {
                        panic!("apply")
                    };
                    Some(reply.unwrap())
                }
                "regrant" => {
                    src.end_grant(grant);
                    grant += 1;
                    view = ViewPort::default();
                    None
                }
                "view-open" => {
                    frames.clear();
                    demand = Some(decode::<Demand>(&SCHEMA, b).unwrap());
                    view.read(src.engine(), grant, 7, b).unwrap()
                }
                "view-close" => view.read(src.engine(), grant, 9, &with_lease).unwrap(),
                "view-credit" => view.read(src.engine(), grant, 10, &with_lease).unwrap(),
                "view-move" | "view-fence" | "view-refusal" | "view-newest" | "view-isolated" => {
                    if op != "view-refusal" {
                        demand = Some(decode::<Demand>(&SCHEMA, b).unwrap());
                    }
                    view.read(src.engine(), grant, 8, &with_lease).unwrap()
                }
                "view-arrival" => {
                    let mut req = lease.to_be_bytes().to_vec();
                    req.extend(encode(&SCHEMA, demand.as_ref().unwrap()).unwrap());
                    assert!(view.read(src.engine(), grant, 8, &req).unwrap().is_none());
                    Some(arrivals.pop_front().unwrap())
                }
                "view-quiet" => {
                    assert!(arrivals.is_empty());
                    None
                }
                "view-current" => {
                    let mut b = Vec::new();
                    let a = current.answer().unwrap();
                    a.head.write(&mut b).unwrap();
                    a.anchor.write(&mut b).unwrap();
                    a.low.write(&mut b).unwrap();
                    a.high.write(&mut b).unwrap();
                    a.rows.write(&mut b).unwrap();
                    Some(b)
                }
                _ => unreachable!(),
            };
            assert_eq!(actual.as_deref(), expected, "step {index} {op}");
            if matches!(op, "apply" | "begin_page" | "cancel_page") {
                if let Some(b) = view.take(src.engine()).unwrap() {
                    arrivals.push_back(b);
                }
            }
            if op.starts_with("view-") && op != "view-current" {
                if let Some(b) = actual.filter(|x| x[1] == 8) {
                    let receipt = decode::<Receipt>(&SCHEMA, &b).unwrap();
                    let owner = (grant, view.lease(), receipt.generation);
                    let next = receipt.next;
                    current = frames.get(&receipt.base).cloned().unwrap_or_default();
                    current
                        .apply(receipt, owner, demand.as_ref().unwrap(), next)
                        .unwrap();
                    frames.insert(next, current.clone());
                }
            }
        }
        assert!(arrivals.is_empty());
    }
    println!("{total} steps");
}

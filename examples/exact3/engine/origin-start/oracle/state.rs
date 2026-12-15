// Drive the original public API with a real worker, then swap its door
// for a controlled transport. Each hand uses an explicit engine verdict.
#[path = "start/support.rs"]
mod support;
use exact_collection_door::*;
use exact_engine_api::Verdict;
use exact_engine_origin::CollectionLinks;
use exact_origin_start::{Collection, Door, Progress, Writer};
use exact_partition_writer::{Answer, NotPosted, Posted, Refused, Report};
use std::{fmt::Write, sync::Arc, time::Duration};

#[derive(Default)]
struct Engine {
    app: String,
    name: String,
    released: Vec<CollectionWork<u32>>,
    seen: Vec<u32>,
    closed: usize,
}
fn op() -> OperationId {
    OperationId {
        epoch: 1,
        counter: 7,
    }
}
fn edit() -> CollectionOp {
    CollectionOp::Edit(Edit {
        collection: 1,
        op: op(),
        expected_head: Default::default(),
        writes: vec![],
    })
}
impl Collection for Engine {
    type Capability = u32;
    fn opening(&mut self) -> Option<CollectionWork<u32>> {
        Some(CollectionWork {
            capability: 0,
            op: CollectionOp::Open {
                app_id: self.app.clone(),
                name: self.name.clone(),
            },
        })
    }
    fn take_collection_work(&mut self) -> Vec<CollectionWork<u32>> {
        std::mem::take(&mut self.released)
    }
    fn deliver_collection(&mut self, cap: &u32, r: CollectionReply) -> Verdict {
        let tag = match r {
            CollectionReply::Edited(EditDelivery::Answer(EditReply::Refused {
                op: id,
                why: OriginRefusal::RecoveryRequired,
            })) => {
                assert_eq!(id, op());
                1
            }
            CollectionReply::Replaced(Err(ReplaceRefusal::Port(
                OriginRefusal::RecoveryRequired,
            ))) => 2,
            CollectionReply::Paged(p)
                if matches!(
                    *p,
                    Err(PageRefused::Replace(ReplaceRefusal::Port(
                        OriginRefusal::RecoveryRequired
                    )))
                ) =>
            {
                3
            }
            CollectionReply::Opened(Err(OriginRefusal::RecoveryRequired)) => 4,
            CollectionReply::Read(Err(OriginRefusal::Store(
                exact_collection_api::origin::StoreWhy::RetryWhenAvailable,
            ))) => 5,
            CollectionReply::Opened(Ok(_)) => 0,
            _ => panic!("unexpected reply"),
        };
        self.seen.push(tag);
        Verdict::ALL[*cap as usize]
    }
    fn close_served(&mut self) {
        self.closed += 1
    }
    fn rollbacks_owed(&self) -> usize {
        3
    }
    fn unshown_refusals(&self) -> usize {
        5
    }
    fn unsaved(&self) -> usize {
        7
    }
    fn unconfirmed(&self) -> usize {
        11
    }
    fn unstored_replies(&self) -> usize {
        13
    }
}
struct TestDoor(Writer<u32>, bool);
impl Door<u32> for TestDoor {
    fn post(&self, work: Posted<u32>) -> Result<(), Box<NotPosted<u32>>> {
        if self.1 {
            return Ok(());
        }
        Err(Box::new(NotPosted {
            work,
            why: Refused::Ended,
        }))
    }
    fn pumped(&self) {
        self.0.pumped()
    }
    fn close(&self) -> Result<usize, Refused> {
        self.0.close().unwrap();
        Err(Refused::Full)
    }
}
fn refusal(tag: u32) -> CollectionReply {
    let why = OriginRefusal::RecoveryRequired;
    match tag {
        1 => CollectionReply::Edited(EditDelivery::Answer(EditReply::Refused { op: op(), why })),
        2 => CollectionReply::Replaced(Err(ReplaceRefusal::Port(why))),
        3 => CollectionReply::Paged(Box::new(Err(PageRefused::Replace(ReplaceRefusal::Port(
            why,
        ))))),
        _ => CollectionReply::Opened(Ok(Default::default())),
    }
}
#[test]
fn harvest_state() {
    let mut rows = String::new();
    for verdict in Verdict::ALL {
        let (_root, path) = support::directory();
        let signal = Arc::new(support::Signal::default());
        let plan = exact_plan::collection::CollectionPlan::decode(
            support::envelope(),
            exact_plan::collection::Admission::Open,
        )
        .unwrap();
        let name = plan.declaration().name.clone();
        let start = exact_origin_start::start(
            CollectionLinks::FLAT,
            support::envelope(),
            path,
            support::native,
            exact_engine_origin::descriptor,
            support::BOUND,
            support::waker(&signal),
            move |launched, _| {
                Ok(Engine {
                    app: launched.app_id,
                    name,
                    ..Default::default()
                })
            },
        )
        .unwrap();
        let Progress::Ready(started) = support::drive(start, &signal).0 else {
            panic!("launch")
        };
        let mut collection = started.with_door(|w| TestDoor(w, false));
        let v = *verdict as u32;
        for tag in 0..4 {
            collection.hand(&v, refusal(tag));
        }
        let before = collection.refused;
        collection.engine.released = [
            CollectionOp::Open {
                app_id: "".into(),
                name: "".into(),
            },
            CollectionOp::Read {
                from: exact_collection_api::Cut::Low,
                limit: 1,
            },
            edit(),
            CollectionOp::Replace { rows: vec![] },
            CollectionOp::CommitPage(Box::new(PageCommit {
                load_id: None,
                page: 1,
                final_page: true,
                rows: vec![],
                next_token: None,
            })),
        ]
        .into_iter()
        .map(|op| CollectionWork { capability: v, op })
        .collect();
        collection.post_released();
        let after = collection.refused;
        let mut collection = collection.with_door(|TestDoor(w, _)| TestDoor(w, true));
        let sender = collection.answers();
        for _ in 0..4 {
            collection.engine.released.push(CollectionWork {
                capability: v,
                op: edit(),
            });
        }
        collection.post_released();
        let outstanding = collection.outstanding;
        for tag in 0..4 {
            sender
                .send(Report::Answered(Answer::Origin {
                    capability: v,
                    reply: refusal(tag),
                }))
                .unwrap();
        }
        let ended = collection.end(Duration::ZERO);
        assert_eq!(ended.store_close, Some(Refused::Full));
        assert_eq!(collection.end(support::BOUND), Default::default());
        let seen = collection
            .engine
            .seen
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join("");
        writeln!(
            rows,
            "{v} {before} {after} {outstanding} {} {} {} {} {} {} {} {seen}",
            collection.outstanding,
            collection.refused,
            ended.unsaved,
            ended.refused,
            ended.unconfirmed,
            ended.unstored_replies,
            collection.engine.closed
        )
        .unwrap();
    }
    std::fs::write(std::env::var_os("OST_STATE").unwrap(), rows).unwrap();
}

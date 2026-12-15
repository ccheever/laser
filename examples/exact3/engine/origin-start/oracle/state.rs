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

impl exact_origin_start::AsyncClose for TestDoor {
    fn detach_on_drop(&mut self) {
        self.0.detach_on_drop()
    }
    fn worker_ended(&self) -> bool {
        self.0.worker_ended()
    }
    fn begin_close(&mut self, closed: impl FnOnce(Result<usize, Refused>) + Send + 'static) {
        closed(self.0.close());
    }
}

#[test]
fn boundaries() {
    use exact_origin_start::{AsyncClose, CloseProgress};
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let (_root, path) = support::directory();
    let plan = exact_plan::collection::CollectionPlan::decode(
        support::envelope(),
        exact_plan::collection::Admission::Open,
    )
    .unwrap();
    exact_origin_start::check_installation_directory(&plan, &path).unwrap();
    for case in 0..6 {
        let signal = Arc::new(support::Signal::default());
        let name = plan.declaration().name.clone();
        let start = exact_origin_start::start(
            CollectionLinks::FLAT,
            support::envelope(),
            path.clone(),
            support::native,
            exact_engine_origin::descriptor,
            if case == 0 {
                Duration::MAX
            } else {
                support::BOUND
            },
            support::waker(&signal),
            move |launched, _| {
                Ok(Engine {
                    app: launched.app_id,
                    name,
                    ..Default::default()
                })
            },
        )
        .unwrap()
        .joining();
        if case == 0 {
            assert!(catch_unwind(AssertUnwindSafe(|| start.deadline())).is_err());
            drop(start);
            continue;
        }
        let Progress::Ready(started) = support::drive(start, &signal).0 else {
            panic!("launch")
        };
        let mut c = started.with_door(|w| TestDoor(w, true));
        let v = Verdict::Accepted as u32;
        match case {
            1 => {
                let (tx, rx) = std::sync::mpsc::channel();
                let close = c.begin_close(move || tx.send(()).unwrap());
                rx.try_recv().unwrap();
                let CloseProgress::Closed(end) = close.pump() else {
                    panic!("close")
                };
                assert_eq!(end.unsaved, 10);
            }
            2 => {
                c.refused = usize::MAX;
                assert!(catch_unwind(AssertUnwindSafe(|| c.hand(&v, refusal(1)))).is_err());
                assert_eq!(c.refused, usize::MAX);
            }
            3 => {
                c.outstanding = 1;
                assert!(catch_unwind(AssertUnwindSafe(|| c.end(Duration::MAX))).is_err());
                assert_eq!(c.end(Duration::ZERO), Default::default());
            }
            4 => {
                c.answers()
                    .send(Report::Answered(Answer::Origin {
                        capability: v,
                        reply: refusal(0),
                    }))
                    .unwrap();
                assert!(catch_unwind(AssertUnwindSafe(|| c.pump())).is_err());
            }
            _ => {
                let (tx, rx) = std::sync::mpsc::channel();
                drop(c.with_door(|TestDoor(w, _)| {
                    let mut worker = w.into_worker();
                    AsyncClose::detach_on_drop(&mut worker);
                    let _ = AsyncClose::worker_ended(&worker);
                    AsyncClose::begin_close(&mut worker, move |r| tx.send(r).unwrap());
                    rx.recv_timeout(support::BOUND).unwrap().unwrap();
                    Transferred(worker)
                }));
            }
        }
    }
}

struct Transferred(exact_partition_writer::Worker<u32>);
impl Door<u32> for Transferred {
    fn post(&self, work: Posted<u32>) -> Result<(), Box<NotPosted<u32>>> {
        self.0.post(work).map_err(Box::new)
    }
    fn pumped(&self) {
        self.0.pumped()
    }
    fn close(&self) -> Result<usize, Refused> {
        self.0.close()
    }
}

// A product may return a plan with a different declaration. Directory
// failures belong to the checked plan, before catalog or worker work.
#[test]
fn selected_directory() {
    use exact_plan::collection::{Admission, CollectionPlan, SelectCollection};
    struct Select(CollectionPlan);
    impl SelectCollection for Select {
        type Checked = CollectionPlan;
        fn select(self, _: CollectionPlan) -> Result<CollectionPlan, String> {
            Ok(self.0)
        }
    }
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../contract/tests/fixtures/account");
    let directory = tempfile::tempdir().unwrap();
    let entry = directory.path().join("app.contract");
    std::fs::copy(fixture.join("app.json"), directory.path().join("app.json")).unwrap();
    let source = std::fs::read_to_string(fixture.join("app.contract"))
        .unwrap()
        .replace("notes", "diary");
    for partition in [true, false] {
        std::fs::write(
            &entry,
            if partition {
                source.clone()
            } else {
                source.replace("  partition account keep-sealed\n", "")
            },
        )
        .unwrap();
        let app = contract::compile_path_collection_mapped(&entry).unwrap();
        let selected = CollectionPlan::decode_with_account(
            &app.envelope,
            Admission::Open,
            CollectionPlan::decode,
        )
        .unwrap();
        assert_eq!(selected.declaration().name, "diary");
        let path = directory.path().join("origin");
        let expected =
            exact_origin_start::check_installation_directory(&selected, &path).unwrap_err();
        assert_eq!(expected.name, "diary");
        assert_eq!(
            expected.why,
            if partition {
                exact_origin_start::Why::AccountDirectory
            } else {
                exact_origin_start::Why::AccountSource("exactAccount".into())
            }
        );
        let error = exact_origin_start::start(
            Select(selected),
            support::envelope(),
            path,
            support::native,
            |_, _| panic!("catalog"),
            support::BOUND,
            || {},
            |_, _| -> Result<Engine, String> { panic!("open") },
        )
        .err()
        .unwrap();
        assert_eq!(error, expected);
    }
}

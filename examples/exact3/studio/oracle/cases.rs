// Same example compiled against stock and the scratch adapter. Record
// public answers and the ordered transport transcript independently.
use exact_engine_api::{CapabilityInfo, Kind};
use exact_session_host::{
    About, Answer as HostAnswer, Answered, Host, Record, Through, Verdict, Work,
};
use exact_studio::{
    api::{self, *},
    Board, Hosts,
};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

include!("fixtures.rs");
type Log = Arc<Mutex<Vec<String>>>;

struct Script {
    about: About,
    id: String,
    calls: Log,
    pending: usize,
    edited: bool,
    text: String,
}
fn job(id: u64, method: &str, url: &str) -> Work<CapabilityInfo> {
    Work {
        capability: CapabilityInfo {
            session: 1,
            ticket: id,
            generation: 2,
            owner: 3,
            kind: Kind::OneShot,
        },
        target: "notes".into(),
        url: url.into(),
        method: method.into(),
        headers: vec![],
        body: vec![],
        forced: false,
        cacheable: false,
    }
}
impl Host for Script {
    fn about(&self) -> &About {
        &self.about
    }
    fn send(&mut self, r: Record) -> HostAnswer {
        self.calls.lock().unwrap().push(format!("{r:?}"));
        let id = self.id.as_str();
        let value = match r {
            Record::Open(_) if id == "open" => Answered::Closed,
            Record::Open(_) if id == "error" => {
                return HostAnswer {
                    at: Default::default(),
                    result: Err(Box::new(self.about.refusal("open"))),
                }
            }
            Record::Open(_) => Answered::Opened(Ok("/".into())),
            Record::Requests if id == "requests" => Answered::Closed,
            Record::Requests => {
                let mut v = vec![job(1, "POST", LIST), job(2, "GET", "skip")];
                if self.pending > 0 {
                    v.push(job(self.pending as u64 + 2, "GET", LIST));
                    v.push(job(900, "GET", NOTE));
                }
                Answered::Requests(v)
            }
            Record::Reply { .. } => {
                self.pending -= 1;
                Answered::Replied(if id == "reply" {
                    Verdict::Cancelled
                } else {
                    Verdict::Accepted
                })
            }
            Record::Url if id == "url" || (self.edited && id == "unreadable") => Answered::Closed,
            Record::Url => Answered::Url("📝".into()),
            Record::Texts(_) if id == "texts" => Answered::Closed,
            Record::Texts(_) => Answered::Texts(vec![self.text.clone()]),
            Record::Style { .. } if id == "style" => Answered::Closed,
            Record::Style { .. } => Answered::Style(None),
            Record::Press(_) | Record::Type { .. } | Record::Back => {
                if let Record::Type { text, .. } = r {
                    self.text = text;
                }
                Answered::Input {
                    through: Through::Engine("script".into()),
                    verdict: if id == "reject" {
                        Verdict::Idle
                    } else {
                        Verdict::Accepted
                    },
                }
            }
            Record::SetToken { .. } if id == "refuse" => Answered::Closed,
            Record::SetToken { .. } => {
                self.edited = true;
                Answered::TokenSet(Applied::Kept)
            }
            Record::Close => Answered::Closed,
            _ => unreachable!(),
        };
        HostAnswer {
            at: Default::default(),
            result: Ok(value),
        }
    }
}

fn emit(board: &mut Board, op: Op) {
    let result = board.call(op.clone());
    println!("{op:?}\t{result:?}");
}

fn case(ids: &[&str], limit: usize, ops: Vec<Op>) {
    let root = std::env::temp_dir().join("script");
    let app = root.join("app");
    std::fs::create_dir_all(&root).unwrap();
    exact_session::copy_app(&notes(), &app).unwrap();
    let log = Log::default();
    let mut hosts = Hosts::default();
    for &id in ids {
        let id = id.to_owned();
        let calls = log.clone();
        hosts = hosts.carrier(
            &id.clone(),
            Arc::new(move |app, dir| {
                calls
                    .lock()
                    .unwrap()
                    .push(format!("launch {id} {:?}", dir.file_name().unwrap()));
                if id == "launch" {
                    return Err("no engine".into());
                }
                let pending = match id.as_str() {
                    "63" => 63,
                    "64" => 64,
                    "ok" => 0,
                    _ => 1,
                };
                let design = if id == "wrong" {
                    "AAAAAAAAAAAAAAAA".into()
                } else {
                    exact_session_host::revision(app)?
                };
                Ok(Box::new(Script {
                    id: id.clone(),
                    pending,
                    edited: false,
                    calls: calls.clone(),
                    text: "original".into(),
                    about: About {
                        host: id.clone(),
                        design,
                        platform: None,
                        refuses: vec![],
                    },
                }))
            }),
        );
    }
    let mut board = Board::new(
        &app,
        &root.join("b"),
        Arc::new(hosts),
        Bounds {
            live: limit,
            refreshes: 1,
        },
    )
    .unwrap();
    for op in ops {
        emit(&mut board, op);
    }
    drop(board);
    println!("host\t{:?}", log.lock().unwrap());
    std::fs::remove_dir_all(root).unwrap();
}
fn scenario(id: &str) -> Scenario {
    let mut s = mock_scenario(id);
    s.host = id.into();
    s
}
fn edit() -> Op {
    Op::Edit {
        token: TOKEN.into(),
        value: VALUE.into(),
    }
}
fn select(n: &str) -> Op {
    Op::Select(n.into())
}
fn input(n: &str) -> Op {
    Op::Input {
        scenario: n.into(),
        input: Input::Type {
            test_id: "title".into(),
            text: DRAFT.into(),
        },
    }
}
fn tick() -> Op {
    Op::Tick { wait_ms: 60000 }
}
fn main() {
    let mut seed = 0xe323_u32;
    let mut random = vec![Op::Declare(vec![scenario("ok"), scenario("mock")])];
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let name = ["ok", "mock", "unknown"][(seed % 3) as usize];
        random.push(match (seed >> 8) % 4 {
            0 => select(name),
            1 => Op::Deselect(name.into()),
            2 => input(name),
            _ => Op::Read,
        });
    }
    case(&["ok", "mock"], 1, random);
    let mut cached = scenario("ok");
    cached.cached = Some(Made {
        design: "not a digest".into(),
        preview: Preview {
            url: "/cache".into(),
            seen: vec![],
        },
    });
    case(
        &["ok"],
        0,
        vec![
            Op::Declare(vec![]),
            Op::Declare(vec![cached]),
            select("ok"),
            tick(),
            Op::Read,
        ],
    );
    case(
        &["ok"],
        1,
        vec![
            Op::Declare(vec![scenario("ok"), scenario("ok")]),
            Op::Read,
            Op::Declare(vec![scenario("ok"), scenario("✗")]),
            Op::Read,
            Op::Declare(vec![scenario("ok")]),
            Op::Declare(vec![scenario("ok")]),
            Op::Edit {
                token: "not-here".into(),
                value: "".into(),
            },
            Op::Read,
        ],
    );
    for id in [
        "launch", "open", "error", "requests", "reply", "url", "wrong", "style", "texts", "reject",
        "63", "64", "failed",
    ] {
        let mut s = scenario(id);
        s.fixture = vec![
            answer(NOTE, Reply::Failed("offline".into())),
            answer(
                LIST,
                if id == "failed" {
                    Reply::Failed("no".into())
                } else {
                    body("notes.json")
                },
            ),
            answer(LIST, Reply::Failed("later".into())),
        ];
        s.prefix = vec![Input::Press("row-2".into()), Input::Back];
        s.reads.push(Read::Style {
            test_id: "title".into(),
            property: "color".into(),
        });
        case(&[id], 1, vec![Op::Declare(vec![s]), select(id), Op::Read]);
    }
    for id in ["launch", "url", "wrong", "mock"] {
        let mut ops = vec![
            Op::Declare(vec![scenario(id)]),
            tick(),
            Op::Read,
            tick(),
            Op::Read,
        ];
        if id == "launch" {
            ops.extend([edit(), tick(), Op::Read]);
        }
        case(&[id], 1, ops);
    }
    case(
        &["reject"],
        1,
        vec![
            Op::Declare(vec![scenario("reject")]),
            input("reject"),
            Op::Read,
        ],
    );
    for ids in [
        vec!["refuse"],
        vec!["refuse", "mock", "unreadable"],
        vec!["mock", "ok", "refuse"],
    ] {
        let mut ops = vec![Op::Declare(ids.iter().map(|id| scenario(id)).collect())];
        ops.extend(ids.iter().map(|id| select(id)));
        ops.extend([edit(), Op::Read]);
        case(&ids, 3, ops);
    }
    for host in ["engine", "web"] {
        let batch = scenarios(host).into_iter().map(|(s, _)| s).collect();
        case(
            &[host],
            2,
            vec![
                Op::Declare(batch),
                select("detail"),
                select("outstanding"),
                input("detail"),
                edit(),
                Op::Read,
                select("list"),
                Op::Deselect("outstanding".into()),
                select("list"),
            ],
        );
    }
}

use exact_session_host::{About, Answer as HostAnswer, Answered, Host, Record};
use exact_studio::{api::*, Board, Hosts};
use std::{path::PathBuf, sync::Arc};
include!("inputs.rs");

pub struct Dummy(pub About);
impl Host for Dummy {
    fn about(&self) -> &About {
        &self.0
    }
    fn send(&mut self, record: Record) -> HostAnswer {
        let result = match record {
            Record::Open(_) => Answered::Opened(Ok("/".into())),
            Record::Requests => Answered::Requests(vec![]),
            Record::Url => Answered::Url("/".into()),
            Record::Texts(_) => Answered::Texts(vec!["ok".into()]),
            Record::Close => Answered::Closed,
            _ => panic!("{record:?}"),
        };
        HostAnswer {
            at: Default::default(),
            result: Ok(result),
        }
    }
}

fn main() {
    let app = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../apps/notes");
    let root = std::env::temp_dir().join("selection");
    let n = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let launches = n.clone();
    let hosts = Arc::new(Hosts::default().carrier(
        "mock",
        Arc::new(move |app, _| {
            launches.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(Box::new(Dummy(About {
                host: "mock".into(),
                design: exact_session_host::revision(app)?,
                platform: None,
                refuses: vec![],
            })))
        }),
    ));
    for limit in [0, 1, 2, usize::MAX] {
        let mut board = Board::new(
            &app,
            &root,
            hosts.clone(),
            Bounds {
                live: limit,
                refreshes: 1,
            },
        )
        .unwrap();
        board
            .call(Op::Declare(vec![mock_scenario("s"), mock_scenario("t")]))
            .unwrap();
        let mut live = 0;
        for (i, name) in ["s", "s", "t"].iter().enumerate() {
            let before = n.load(std::sync::atomic::Ordering::SeqCst);
            let ans = board.call(Op::Select(name.to_string()));
            let tag = match ans {
                Err(r) if r.code == Code::LiveBound => 1,
                Ok(Said::Board(_)) => 2 * (n.load(std::sync::atomic::Ordering::SeqCst) - before),
                _ => panic!("{ans:?}"),
            };
            let selected = i == 1 && live > 0;
            println!("pub fn test_select_{limit}_{i}() -> bool:\n\treturn studio_select(selected: {selected}, live: {live}, limit: {limit})=={tag}");
            if tag == 2 {
                live += 1
            }
        }
    }
}

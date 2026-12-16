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
    refusals(&app, &root, hosts.clone());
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

// Exercise the actual host diagnostics on this OS. Never freeze a temporary
// path or an OS error string into the portable K vectors.
fn refusals(app: &std::path::Path, root: &std::path::Path, hosts: Arc<Hosts>) {
    let missing = std::env::temp_dir().join("missing");
    std::fs::create_dir(&missing).unwrap();
    let zero = || Bounds {
        live: 0,
        refreshes: 0,
    };
    for manifest in ["{}", r#"{"forma":"no-design"}"#] {
        std::fs::write(missing.join("app.json"), manifest).unwrap();
        let expected = exact_session_host::revision(&missing).unwrap_err();
        let err = Board::new(&missing, root, hosts.clone(), zero())
            .err()
            .unwrap();
        assert_eq!(err.code, Code::NotReproduced);
        assert_eq!(err.message, expected);
        assert_eq!(
            err.fix,
            "Restore the source and design before declaring the board"
        );
    }
    std::fs::remove_dir_all(missing).unwrap();
    let mut b = Board::new(app, root, hosts, zero()).unwrap();
    for (i, (name, host)) in [("x", "unavailable"), ("unavailable", "x")]
        .into_iter()
        .enumerate()
    {
        let mut sc = mock_scenario(name);
        sc.host = host.into();
        let refusal = b.call(Op::Declare(vec![sc])).unwrap_err();
        assert_eq!(refusal.code, Code::NoHost);
        let bytes = |s: &str| s.bytes().map(|c| format!("\\x{c:02x}")).collect::<String>();
        println!(
            r#"pub fn test_nohost_{i}() -> bool:
	return studio_nohost_vector(name: b"{name}", host: b"{host}", message: b"{}", fix: b"{}")"#,
            bytes(&refusal.message),
            bytes(&refusal.fix)
        );
    }
    let mut bad = mock_scenario("x");
    bad.host = "unavailable".into();
    let valid = mock_scenario("x");
    let mut rejected = |op, code| assert_eq!(b.call(op).unwrap_err().code, code);
    rejected(
        Op::Declare(vec![valid.clone(), bad.clone()]),
        Code::Declared,
    );
    rejected(Op::Declare(vec![bad.clone(), valid.clone()]), Code::NoHost);
    rejected(Op::Select("x".into()), Code::Unknown);
    b.call(Op::Declare(vec![valid])).unwrap();
    assert_eq!(
        b.call(Op::Declare(vec![bad])).unwrap_err().code,
        Code::Declared
    );
    assert_eq!(
        b.call(Op::Select("x".into())).unwrap_err().code,
        Code::LiveBound
    );
}

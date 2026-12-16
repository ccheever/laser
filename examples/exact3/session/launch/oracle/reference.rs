use exact_session::{after_close, api::Ended};
use serde_json::json;

fn record(run: bool, closed: bool, left: Ended) {
    let args = json!([run, closed, left]);
    let result = after_close(
        run.then_some(37).ok_or("run".to_string()),
        closed.then_some(left).ok_or("close".to_string()),
    );
    let (status, first, text) = match result {
        Ok((37, warnings)) => {
            let first = warnings
                .first()
                .filter(|s| !s.starts_with("the collection's store"))
                .map_or(0, String::len);
            (0, first, warnings.concat())
        }
        Ok(_) => panic!("result payload changed"),
        Err(e) if e == "run" => (1, 0, String::new()),
        Err(e) if e == "close" => (2, 0, String::new()),
        Err(e) => (3, 0, e),
    };
    println!("{}", json!(["end", args, status, first, text]));
}

fn main() {
    launch_cases();
    for run in [true, false] {
        for closed in [true, false] {
            record(run, closed, Ended::default());
        }
    }
    for (a, b, c, ms) in [
        (1, 0, 0, 0),
        (2, 0, 0, 0),
        (0, 1, 0, 0),
        (0, 0, 1, 1000),
        (0, 0, 2, 0),
        (1, 1, 0, 1),
        (0, 2, 3, 250),
        (3, 0, 1, 1001),
        (1, 1, 1, u64::MAX),
        (0, 0, usize::MAX, 2000),
    ] {
        record(
            true,
            true,
            Ended {
                unsaved: a + b + c,
                refused: a,
                unconfirmed: b,
                within_ms: ms,
                unstored_replies: 1,
                store_close: Some("ignored".into()),
            },
        );
    }
    for replies in [0, 1, 2, usize::MAX] {
        for why in [None, Some(""), Some("I/O – δ\n")] {
            record(
                true,
                true,
                Ended {
                    unstored_replies: replies,
                    store_close: why.map(String::from),
                    ..Ended::default()
                },
            );
        }
    }
    let mut s = 173u64;
    let mut roll = || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
        s >> 32
    };
    for _ in 0..16 {
        let (a, b, c) = (roll() as usize, roll() as usize, roll() as usize);
        record(
            true,
            true,
            Ended {
                unsaved: a + b + c,
                refused: a,
                unconfirmed: b,
                within_ms: roll(),
                ..Ended::default()
            },
        );
    }
}

// The same app inputs as the notebook, served, origin and close tests.
// Check both sides of each real socket. Obtain the compile diagnostic
// from Contract and the publication of the data path from the session.
fn launch_cases() {
    use exact_session::{
        self as session,
        api::{self, Answer, Op, Reply, Request},
        Hosts, Started,
    };
    use std::{io::BufReader, os::unix::net::UnixStream, path::Path, sync::Arc};
    for name in [
        "../apps/hello",
        "tests/fixtures/origin-notes",
        "../apps/notebook",
        "tests/fixtures/served-products",
    ] {
        let root = tempfile::tempdir().unwrap();
        let app = root.path().join("app");
        session::copy_app(&Path::new(env!("CARGO_MANIFEST_DIR")).join(name), &app).unwrap();
        let dir = root.path().join("session");
        let data = root.path().join("data");
        let compile = contract::compile_path_mapped(&app.join("app.contract"))
            .err()
            .map(|e| e.id);
        let launch = |app: &Path| {
            session::start_app_with_data(
                &dir,
                app,
                Hosts::default(),
                Arc::new(|_| panic!("unexpected carrier")),
                Some(data.clone()),
            )
        };
        let Started::New(handle) = launch(&app).unwrap() else {
            panic!("fresh session")
        };
        let attached = matches!(launch(&root.path().join("missing")), Ok(Started::Attached));
        let mut reader = BufReader::new(UnixStream::connect(session::socket(&dir)).unwrap());
        let mut wire = Vec::new();
        for (seq, op) in [(2, Op::Close), (1, Op::Url), (2, Op::Close)] {
            let closing = matches!(op, Op::Close);
            api::send(reader.get_mut(), &Request { seq, op }).unwrap();
            let reply: Reply = api::receive(&mut reader).unwrap().unwrap();
            let action = match reply.result {
                Err(r) if r.code == api::Code::OutOfOrder => 2,
                Ok(Answer::Url(_)) => 0,
                Ok(Answer::Closed(_)) => 3,
                other => panic!("{name}: {other:?}"),
            };
            wire.push((seq, closing, reply.seq, action));
        }
        handle.join();
        assert!(!session::socket(&dir).exists());
        println!(
            "{}",
            json!(["launch", name, compile, data.exists(), attached, wire])
        );
    }
}

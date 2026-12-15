// The stock release assertion can abort before Url. Exercise the full
// request sequence separately, leaving release.rs and its result intact.
use exact_session::api::{Answer, Op};
use exact_session::client::Client;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

#[test]
fn url_after_seeded_walk() {
    let built = std::env::var_os("EXACT_SESSION_BINARY").unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = std::env::temp_dir().join(format!("url-after-walk-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let renamed = dir.with_extension("walk-check");
    std::fs::copy(built, &renamed).unwrap();
    let mut session = Command::new(&renamed)
        .arg("--session")
        .arg(root.join("apps/web-fixture/routes"))
        .arg(&dir)
        .env(exact_session_verify::SEED, "restores-panic")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut ready = String::new();
    BufReader::new(session.stdout.take().unwrap())
        .read_line(&mut ready)
        .unwrap();
    assert_eq!(ready.trim(), "ready");
    let client = Client::connect(&dir).unwrap();
    let Ok(Answer::Handle(handle)) = client.call(Op::StartVerify {
        depth: Some(2),
        states: None,
        merge: None,
    }) else {
        panic!("no handle")
    };
    let Ok(Answer::OpenDone(receipt)) = client.call(Op::WaitHandle {
        handle: handle.handle,
        within_ms: 600_000,
    }) else {
        panic!("no receipt")
    };
    let response = client.call(Op::Url);
    exact_session::close(&dir).unwrap();
    session.wait().unwrap();
    std::fs::remove_file(&renamed).unwrap();
    // Closing the session can remove its own state directory.
    if let Err(error) = std::fs::remove_dir_all(&dir) {
        assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "{error}");
    }
    let failure = receipt.result["claims"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["fact"] == "no-runtime-error")
        .unwrap();
    assert_eq!(failure["verdict"], "false");
    assert!(receipt.text.contains("router URL is refused"));
    assert!(matches!(response, Ok(Answer::Url(_))), "{response:?}");
}

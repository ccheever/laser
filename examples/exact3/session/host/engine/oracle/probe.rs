use exact_session_host::{Host, Record, StagedStyle};
use exact_session_host_engine::Interim;
use std::{
    fs,
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
};
fn main() {
    let dir = PathBuf::from(std::env::var_os("SESSION_PROBE_DIR").unwrap());
    let rev = dir.join("revision");
    fs::create_dir_all(&rev).unwrap();
    fs::write(rev.join("app.contract"), b"test").unwrap();
    fs::write(rev.join("app.json"), r#"{"forma":"a.forma"}"#).unwrap();
    fs::write(rev.join("a.forma"), b"A").unwrap();
    fs::write(rev.join("b.forma"), b"B").unwrap();
    println!("digest {}", exact_session_host::revision(&rev).unwrap());
    println!(
        "alternate {}",
        exact_session_host::revision_of(b"B", b"test")
    );

    let source = dir.join("capture");
    fs::create_dir_all(&source).unwrap();
    let original = "component App:\n  view:\n    text \"Hi\"\n\n";
    fs::write(source.join("app.contract"), original).unwrap();
    let active = dir.join("active");
    let mut launch = Interim::launch(&source, &active).unwrap();
    fs::write(
        active.join("app/app.contract"),
        original.replace("Hi", "Yo"),
    )
    .unwrap();
    let restored = dir.join("restored");
    let mut replay = launch.replay_copy(&restored).unwrap().unwrap();
    println!(
        "restored {:?}",
        fs::read_to_string(restored.join("app/app.contract")).unwrap()
    );
    replay.send(Record::Close).result.unwrap();
    launch.send(Record::Close).result.unwrap();
    let app = dir.join("source");
    fs::create_dir_all(&app).unwrap();
    fs::write(
        app.join("app.contract"),
        "component App:\n  view:\n    text \"Hi\"\n",
    )
    .unwrap();
    let mut host = Interim::launch(&app, &dir.join("main")).unwrap();
    let mut second = host.replay_copy(&dir.join("second")).unwrap().unwrap();
    assert_eq!(host.about().design, second.about().design);
    println!("copy {}", second.about().design);
    let token = second.send(Record::SetToken {
        name: "missing".into(),
        value: "9".into(),
        range: None,
    });
    println!("token accepted {}", token.result.is_ok());
    let receipt = second.send_journaled(Record::Close);
    receipt.answer.result.unwrap();
    println!("close {:?}", receipt.disposition);
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let misuse = catch_unwind(AssertUnwindSafe(|| {
        let _ = host.staged_style(Record::Back, "stale", Box::new(|| panic!("committed")));
    }));
    std::panic::set_hook(hook);
    let misuse = misuse.err().expect("bad record did not panic");
    let msg = misuse
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| misuse.downcast_ref::<&str>().copied())
        .unwrap();
    assert!(msg.contains("only SetStyle enters staged_style"));
    println!("misuse {msg}");
    let record = Record::SetStyle {
        test_id: "missing".into(),
        property: "gap".into(),
        value: "9".into(),
    };
    let (_, err) = host
        .staged_style(record, "stale", Box::new(|| panic!("committed")))
        .err()
        .unwrap();
    assert!(err.message.contains("stale source preimage"));
    println!("preimage {}", err.message);
    let path = dir.join("main/app/app.json");
    fs::write(&path, r#"{"forma":"no-such.forma"}"#).unwrap();
    let missing = exact_session_host::revision(&dir.join("main/app")).unwrap_err();
    println!(
        "revision {}",
        missing.replace(dir.to_str().unwrap(), "<app>")
    );
    // With no saved token edit, replay must copy before reading the bad manifest.
    let bad = dir.join("bad");
    assert!(host.replay_copy(&bad).is_err());
    println!("copied {}", bad.join("app/app.contract").is_file());
    let failure = host.send(Record::Relaunch).result.err().unwrap();
    println!("error id {}", failure.id);
    assert!(
        failure.message.contains("no-such.forma"),
        "{}",
        failure.message
    );
    println!(
        "read {}",
        failure.message.replace(dir.to_str().unwrap(), "<app>")
    );
    fs::remove_file(path).unwrap();
    host.send(Record::Close).result.unwrap();
}

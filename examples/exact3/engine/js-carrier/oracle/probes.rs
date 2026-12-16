// Compiled separately into copies of each library with private visibility.
use super::*;
use exact_plan::Value;

fn fixture() -> Compiled {
    let plan=contract::compile("component Calls\n  resource label = heading() as shape string else empty()\n  view\n    text label testId=\"heading\"\n").unwrap();
    let src = "export function heading(): string { return 'Ready'; }";
    let bytecode = exact_js_ibex_compile::compile_module("app.ts", src)
        .unwrap()
        .bytes;
    Compiled { plan, bytecode }
}

#[test]
fn real_ibex_and_publication() {
    let o = Options::default();
    let mut cache = None;
    let c = fixture();
    let exec = Execution::open(&c, &o).unwrap();
    let bad = Execution::keep(&mut cache, Ok((exec, c)), true, Duration::from_secs(30));
    assert!(matches!(bad, Err(BuildFailure::Deadline(_))));
    assert!(cache.is_none());
    let c = fixture();
    let exec = Execution::open(&c, &o).unwrap();
    let mut exec = Execution::keep(&mut cache, Ok((exec, c)), false, o.bundle_timeout)
        .ok()
        .unwrap();
    assert!(cache.is_some());
    let empty = Value::list(vec![]).to_bytes();
    let call = |name: &str, args: Vec<u8>| Asked {
        source: name.into(),
        args,
        key: u64::MAX,
    };
    for (name, args, kind) in [
        ("absent", empty.clone(), CallFailureKind::UnknownSource),
        ("heading", vec![], CallFailureKind::BadArguments),
    ] {
        let Reply::Called(Err(why)) = exec.run(&call(name, args), &o) else {
            panic!()
        };
        assert_eq!(why.kind, kind);
        println!("fault {why:?}");
    }
    let too_long = "x".repeat(4097);
    let Reply::Called(Err(f)) = exec.run(&call(&too_long, empty.clone()), &o) else {
        panic!()
    };
    assert_eq!(f.kind, CallFailureKind::Unavailable);
    println!(
        "large {:?}",
        f.message
            .strip_prefix(&format!("[wire:v2] encode {too_long}: "))
            .unwrap()
    );
    let ask = call("heading", empty);
    let expected = Reply::Called(Ok(Value::str("Ready").to_bytes()));
    assert_eq!(exec.run(&ask, &o), expected);
    let slot = Mutex::new(cache);
    let mut next = Execution::prepare(Path::new("."), &[], &o, &slot)
        .ok()
        .unwrap();
    assert_eq!(next.run(&ask, &o), expected);
    let w = o.counts.read();
    assert_eq!((w.bundles, w.runtimes, w.invoked), (0, 3, 2));
    println!("work {w:?}");
}
#[test]
fn deadline_child() {
    if let Some(value) = std::env::var_os("JC_TEST_CHILD") {
        if value == "sleep" {
            std::thread::sleep(Duration::from_secs(60))
        }
        println!("stream-a");
        eprintln!("stream-b");
    }
}
#[test]
fn deadline_live() {
    let command = |arg: &str| {
        let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
        cmd.args(["--exact", "probes::deadline_child", "--nocapture"])
            .env("JC_TEST_CHILD", arg);
        cmd
    };
    let out = Deadline::new(Duration::from_secs(20))
        .output(&mut command("ok"))
        .unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8(out.stdout).unwrap().contains("stream-a"));
    assert!(String::from_utf8(out.stderr).unwrap().contains("stream-b"));
    let err = Deadline::new(Duration::from_millis(100))
        .output(&mut command("sleep"))
        .unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::TimedOut);
    assert_eq!(err.to_string(), "app.ts bundle deadline expired");
    let mut d = Deadline::new(Duration::from_secs(10));
    assert!(!d.expired());
    d.expire_now();
    assert!(d.expired());
    assert!(d.output(&mut command("ok")).is_err());
    let mut absent = std::process::Command::new("jc-definitely-not-a-real-command");
    let err = Deadline::new(Duration::from_secs(10))
        .output(&mut absent)
        .unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
}

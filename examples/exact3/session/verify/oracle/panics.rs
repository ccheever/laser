use exact_core_engine::{Compiled, CoreEngine};
use exact_engine_api::{Engine, Event, Verdict};
use exact_session::{Carries, Provenance};
use std::panic::{catch_unwind, AssertUnwindSafe};
mod k {
    include!("adapter/seed.rs");
}

fn check<E: Engine + Carries + Provenance>(
    engine: &mut E,
    node: u32,
    replay: bool,
) -> (Option<String>, Result<Verdict, String>) {
    engine.open("/items/1").unwrap();
    assert!(matches!(
        engine.dispatch_type("x", "".into()),
        Err(Verdict::Ended)
    ));
    assert!(engine.take_calls().is_empty());
    assert!(engine.development_locations().is_none());
    assert!(engine.plain_mounts().is_none());
    let result = catch_unwind(AssertUnwindSafe(|| {
        let event = Event::Press { node };
        if replay {
            return engine.replay_event(event, None, false);
        }
        match engine.post(event) {
            Verdict::Queued => engine.run(),
            v => v,
        }
    }))
    .map_err(|err| *err.downcast::<String>().unwrap());
    let refusal = engine
        .turns(0)
        .last()
        .and_then(|t| engine.detail(t.index))
        .and_then(|d| d.refusal);
    (refusal, result)
}

fn vector(reason: Option<&str>, want: Option<&str>) {
    let mut slot = [0];
    let mut text = [0; 512];
    let op = vfy::vfy_seed(
        2,
        0,
        reason.is_some(),
        reason.unwrap_or_default().as_bytes(),
        &mut slot,
        &mut text,
    )
    .unwrap();
    assert_eq!(
        match op {
            3 => None,
            4 => Some(std::str::from_utf8(&text[..slot[0] as usize]).unwrap()),
            _ => panic!("seed operation {op}"),
        },
        want
    );
    println!("{}", serde_json::json!([reason, want]));
}

pub fn run() {
    let path = std::path::Path::new(env!("RUST_TREE")).join("apps/web-fixture/routes/app.contract");
    let compiled = Compiled::new(&path).unwrap();
    let mut lost = 0;
    for replay in [false, true] {
        for node in [28, 26, 1] {
            let make = || CoreEngine::compiled(&compiled, 1).unwrap();
            let original = check(&mut crate::seed::Panics(make()), node, replay);
            let actual = check(&mut k::Panics(make()), node, replay);
            assert_eq!(actual, original);
            lost += usize::from(original.1.is_err());
            vector(
                original.0.as_deref(),
                original.1.as_ref().err().map(String::as_str),
            );
        }
    }
    assert!(lost > 0);
    for reason in [
        "",
        "a",
        "the location table refuse",
        "the location table refuses",
        "the location table refuses it",
        "éthe location table refuses",
        "the location table refuseS",
        "not the location table refuses xyz",
        "the location table refuses\nthe location table refuses",
    ] {
        let want = reason
            .contains("the location table refuses")
            .then(|| format!("router URL is refused: {reason}"));
        vector(Some(reason), want.as_deref());
    }
    eprintln!("seed {lost} restored panics in 6 launches");
}

pub fn bench() {
    use std::{hint::black_box, time::Instant};
    let path = std::path::Path::new(env!("RUST_TREE")).join("apps/web-fixture/routes/app.contract");
    let compiled = Compiled::new(&path).unwrap();
    let make = || CoreEngine::compiled(&compiled, 1).unwrap();
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for (name, node) in [("restore", 28), ("ordinary", 1)] {
        let expected = check(&mut crate::seed::Panics(make()), node, false);
        assert_eq!(expected, check(&mut k::Panics(make()), node, false));
        eprintln!(
            "{name} holder_k={} holder_rust={} message_bytes={} k_ordinal_bytes=8",
            std::mem::size_of::<k::Panics>(),
            std::mem::size_of::<crate::seed::Panics>(),
            expected.1.as_ref().err().map_or(0, |s| s.len())
        );
        let measure = |laser: bool| {
            let start = Instant::now();
            for _ in 0..16 {
                let got = if laser {
                    check(&mut k::Panics(make()), black_box(node), false)
                } else {
                    check(&mut crate::seed::Panics(make()), black_box(node), false)
                };
                assert_eq!(got, expected);
            }
            start.elapsed().as_nanos()
        };
        black_box((measure(true), measure(false)));
        for i in 0..21 {
            let a = measure(i % 2 == 1);
            let b = measure(i % 2 == 0);
            let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
            println!("{name} {r} {k} {}", measure(false));
        }
    }
    std::panic::set_hook(hook);
}

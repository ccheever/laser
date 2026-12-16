// Real threads, callbacks and sticky preparation errors without a TS toolchain.
use exact_engine_api::{CallFailureKind, Reply};
use exact_engine_carrier::{Asked, Heard};
use exact_engine_js_carrier::{Carrier, Options};
use std::{
    path::Path,
    sync::{mpsc, Arc},
    time::Duration,
};
#[test]
fn ordered_invalid_plan_is_prepared_only_once() {
    let options = Options::default();
    let counts = options.counts.clone();
    let (tx, rx) = mpsc::channel();
    let mut c = Carrier::start(
        Path::new("."),
        vec![],
        options,
        Arc::new(move |h| tx.send(h).unwrap()),
        |e| panic!("{e}"),
    )
    .unwrap();
    for key in 1..=3 {
        c.ask(Asked {
            key,
            source: format!("test{key}"),
            args: vec![],
        })
        .unwrap()
    }
    for key in 1..=3 {
        let Heard::Answered(a) = rx.recv_timeout(Duration::from_secs(10)).unwrap() else {
            panic!()
        };
        assert_eq!(a.key, key);
        let Reply::Called(Err(f)) = a.reply else {
            panic!()
        };
        assert_eq!(f.kind, CallFailureKind::Unavailable);
        assert!(f.message.starts_with(&format!("test{key}: ")));
    }
    drop(c);
    let w = counts.read();
    assert_eq!(
        (w.threads, w.joined, w.bundles, w.runtimes, w.asked, w.invoked, w.answered),
        (1, 1, 1, 0, 3, 0, 3)
    );
}
#[test]
fn panic_reports_loss() {
    let (tx, rx) = mpsc::channel();
    let mut c = Carrier::start(
        Path::new("."),
        vec![],
        Options::default(),
        Arc::new(|_| panic!("callback")),
        move |e| tx.send(e).unwrap(),
    )
    .unwrap();
    c.ask(Asked {
        key: 1,
        source: "π".to_owned(),
        args: vec![],
    })
    .unwrap();
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(10)).unwrap(),
        "the app.ts module thread panicked while answering π. Reopen the session."
    );
    drop(c)
}

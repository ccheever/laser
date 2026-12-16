//! Paths whose outcome depends on one K answer that the pinned tests never
//! make visible: a config read that fails, a carrier that stops reading, a
//! full and a disconnected drawing queue, and the drawing roster a worker
//! prints. Public API only, so the same file passes against the original
//! Rust crate (see oracle/run.py `edges` and research.md). Installed as
//! tests/port_edges.rs and run with `--cfg exact_canvas_draw`.
#![cfg(exact_canvas_draw)]

use exact_data_seam::exact_canvas::{Context2d, DrawError, Frame};
use exact_data_seam::{DataError, DataSource, Value};
use exact_engine_api::*;
use exact_engine_carrier::{built, Asked, Carrier, DrawCarrier, DrawWork, Heard};
use std::process::Command;
use std::sync::mpsc::{self, TrySendError};
use std::thread;
use std::time::Duration;

const WAIT: Duration = Duration::from_secs(30);

struct Idle(Vec<(String, usize)>);
impl DataSource for Idle {
    fn query(&mut self, name: &str, _: &[Value]) -> Result<Value, DataError> {
        Err(DataError::UnknownSource(name.into()))
    }
    fn canvas_surfaces(&self) -> Vec<(String, usize)> {
        self.0.clone()
    }
    fn draw_2d(&mut self, _: &str, _: &[Value], _: &Context2d, _: &Frame) -> Result<bool, DrawError> {
        Ok(false)
    }
}

fn idle() -> Idle {
    Idle(vec![("rectangle".into(), 1)])
}

fn request(version: u64) -> DrawWork<u64> {
    DrawWork::Draw(DrawRequest {
        capability: version,
        identity: DrawIdentity {
            session: 7,
            incarnation: DrawSession::new(7).advance().stamp().clone(),
            node: 3,
            generation: 1,
            version,
        },
        surface: "rectangle".into(),
        args: Value::list(vec![Value::Number(2.)]).to_bytes(),
        names: vec![],
        content: DrawBox { x: 0., y: 0., width: 20., height: 10. },
        environment: DrawEnvironment::default(),
        scale: 2.,
        time_ms: 10.,
        mounted_ms: 0.,
        cause: DrawCause::Mount,
        recorder: 1,
    })
}

/// While the worker is still starting, sixteen draws fill the queue one
/// credit at a time, the seventeenth is answered Full through the reply,
/// and a retirement comes back. The first dequeue from the full queue
/// notifies `freed` once, and every credit returns.
#[test]
fn a_full_queue_answers_full_and_frees_once() {
    let (release, parked) = mpsc::channel::<()>();
    let (tell, hear) = mpsc::channel();
    let (freed, notified) = mpsc::channel();
    let carrier = DrawCarrier::start_checked(
        move || {
            parked.recv().unwrap();
            idle()
        },
        |_| Ok(()),
        move |cap, reply| tell.send((cap, reply)).unwrap(),
        move || freed.send(()).unwrap(),
    )
    .unwrap();
    assert_eq!(carrier.room(), 16);
    for key in 1..=16u64 {
        carrier.post(request(key)).unwrap();
        assert_eq!(carrier.room(), 16 - key as usize, "credit after draw {key}");
    }
    carrier.post(request(17)).unwrap();
    let full = hear.recv_timeout(WAIT);
    assert!(
        matches!(full, Ok((17, Reply::Drawn(Err(DrawFailure::Full))))),
        "the seventeenth draw needs Full, got {full:?}"
    );
    let retire = carrier.post(DrawWork::Retire(9));
    assert!(
        matches!(retire, Err(TrySendError::Full(DrawWork::Retire(9)))),
        "a retirement into a full queue comes back, got {retire:?}"
    );
    assert_eq!(carrier.room(), 0);
    assert!(notified.try_recv().is_err(), "nothing was dequeued yet");
    release.send(()).unwrap();
    for key in 1..=16u64 {
        let drawn = hear.recv_timeout(WAIT);
        assert!(
            matches!(&drawn, Ok((k, Reply::Drawn(Ok(_)))) if *k == key),
            "draw {key} is answered in order, got {drawn:?}"
        );
    }
    notified.recv_timeout(WAIT).expect("the first dequeue frees room");
    assert!(notified.recv_timeout(Duration::from_millis(500)).is_err(), "freed once");
    assert_eq!(carrier.room(), 16);
}

/// A reply callback that panics unwinds the worker thread and drops the
/// queue's receiver. A post after that reserves a credit, fails to send,
/// returns the work as disconnected and gives the credit back.
#[test]
fn a_send_to_a_dead_worker_returns_its_credit() {
    let (tell, hear) = mpsc::channel();
    let carrier = DrawCarrier::start(idle, move |cap: u64, _| {
        tell.send(cap).unwrap();
        panic!("the reply callback panicked");
    })
    .unwrap();
    carrier.post(request(1)).unwrap();
    assert_eq!(hear.recv_timeout(WAIT).unwrap(), 1);
    thread::sleep(Duration::from_secs(1));
    let mut room = 16;
    loop {
        match carrier.post(DrawWork::Retire(2)) {
            Ok(()) => room -= 1,
            Err(TrySendError::Disconnected(DrawWork::Retire(2))) => break,
            other => panic!("the worker is gone, got {other:?}"),
        }
        thread::sleep(Duration::from_millis(100));
    }
    assert!(room > 0);
    assert_eq!(carrier.room(), room, "the failed send returns its credit");
}

/// The worker prints its roster as serde_json prints the surface list.
#[test]
fn the_drawing_roster_is_serde_json() {
    let surfaces = vec![
        ("rectangle".to_string(), 1usize),
        ("quote \" and \\ slash".into(), 0),
        ("tab\tnl\nnul\0 é 😀 \u{7f} \u{2028}".into(), usize::MAX),
        (String::new(), 2),
    ];
    if std::env::var_os("PORT_EDGES_ROSTER").is_some() {
        exact_engine_carrier::serve_drawing(Idle(surfaces));
        std::process::exit(0);
    }
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["the_drawing_roster_is_serde_json", "--exact", "--nocapture", "--test-threads=1"])
        .env("PORT_EDGES_ROSTER", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let expected = serde_json::to_string(&surfaces).unwrap() + "\n";
    // The child's test harness prints its own header before the roster.
    let stdout = String::from_utf8_lossy(&out.stdout);
    let printed = stdout.split_once("the_drawing_roster_is_serde_json ... ").map(|(_, r)| r);
    assert_eq!(printed, Some(expected.as_str()));
}

/// A config path that cannot be read for a reason other than absence
/// stops the build with the path and the I/O error.
#[test]
fn an_unreadable_cargo_config_stops_the_build() {
    let app = tempfile::tempdir().unwrap();
    let data = app.path().join("data");
    std::fs::create_dir_all(data.join("src")).unwrap();
    std::fs::create_dir_all(data.join(".cargo/config")).unwrap();
    std::fs::write(
        data.join("Cargo.toml"),
        "[package]\nname = \"edge-data\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(data.join("src/lib.rs"), "impl DataSource for Edge {}\n").unwrap();
    let config = data.canonicalize().unwrap().join(".cargo/config");
    let error = std::fs::read(&config).unwrap_err();
    assert_eq!(built(app.path()), Err(format!("{}: {error}", config.display())));
}

/// A carrier that closes its input is heard as a stopped writer, with the
/// write error, before its output closes.
#[cfg(unix)]
#[test]
fn a_carrier_that_stops_reading_is_heard() {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", "exec 0<&-; exec sleep 60"]);
    let (tell, heard) = mpsc::channel();
    let mut carrier = Carrier::start(command, move |h| drop(tell.send(h))).unwrap();
    let args = Value::list(vec![]).to_bytes();
    for key in 0..300 {
        let asked = Asked { key, source: "echo".into(), args: args.clone() };
        if carrier.ask(&asked).is_err() {
            break;
        }
        thread::sleep(Duration::from_millis(100));
    }
    let first = heard.recv_timeout(WAIT);
    assert!(
        matches!(&first, Ok(Heard::WriteFailed(why)) if why.starts_with("the carrier does not read: ")),
        "{first:?}"
    );
    let error = std::io::Error::from_raw_os_error(32);
    assert_eq!(first.unwrap(), Heard::WriteFailed(format!("the carrier does not read: {error}")));
    drop(carrier);
}

use super::*;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;
include!("../examples/probe.inc");

fn idle() -> Probe {
    let (log, rx) = channel();
    Probe {
        log,
        _log_rx: Some(rx),
        entered: channel().0,
        release: channel().1,
        slow: false,
        retry_due: false,
        queued: None,
        revisions: channel().1,
        _local: std::rc::Rc::new(()),
    }
}

fn scroll(key: u64) -> Event {
    let mut r = Observation {
        session: 7,
        revision: 11,
        generation: 4,
        node: 9,
        node_generation: 2,
        interaction: 0,
        kind: Observed::Scroll as _,
        phase: Phase::Changed as _,
        value_offset: 0,
        value_count: 0,
    };
    match key {
        0 => r.session += 1,
        1 => r.generation += 1,
        2 => r.node += 1,
        3 => r.node_generation += 1,
        4 => r.revision -= 1,
        5 => r.revision += 1,
        6 => r.kind += 1,
        7 => r.phase = Phase::Completed as _,
        8 => r.phase = 0,
        _ => (),
    }
    Event::Observed {
        record: r,
        value: vec![],
    }
}

#[test]
fn seeded_boundaries() {
    let mut seed = 0x3e7_u64;
    for cap in [1, 2, 3, 8, 31] {
        let (release, wait) = channel();
        let w = Worker::start(
            cap,
            move || {
                wait.recv().unwrap();
                idle()
            },
            || {},
        )
        .unwrap();
        for _ in 0..96 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let event = scroll((seed >> 32) % 12);
            let _ = match (seed >> 24) % 5 {
                0 => w.post(event),
                1 => w.post_reserving_slot(event),
                2 => w.post_scroll_coalesced(event),
                3 => w.post_scroll_or_wake(event),
                _ => w.set_window_page(false, true, 0),
            };
        }
        drop(w);
        release.send(()).unwrap();
    }
    for key in 0..10 {
        let (release, wait) = channel();
        let w = Worker::start(
            4,
            move || {
                wait.recv().unwrap();
                idle()
            },
            || {},
        )
        .unwrap();
        let first = w.post_scroll_coalesced(scroll(9)).unwrap();
        let second = w.post_scroll_or_wake(scroll(key)).unwrap();
        assert_eq!(first == second, matches!(key, 5 | 9));
        release.send(()).unwrap();
        w.stop_and_join();
    }
}

#[test]
fn time_extremes() {
    let (release, wait) = channel();
    let samples = Mutex::new(
        [
            0.,
            -0.,
            f64::from_bits(1),
            -1.,
            f64::MAX,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
        ]
        .into_iter(),
    );
    let w = Worker::start_with_clock(
        4,
        move || {
            wait.recv().unwrap();
            idle()
        },
        || {},
        move || samples.lock().unwrap().next().unwrap(),
        |_, _, _| Verdict::Accepted,
    )
    .unwrap();
    for _ in 0..8 {
        let _ = w.post_scroll_or_wake(scroll(9));
    }
    release.send(()).unwrap();
    w.stop_and_join();
}

#[test]
fn interrupted_turn() {
    let (release, wait) = channel();
    let (wake, rx) = channel();
    let w = Worker::start_with_window_events(
        4,
        move || {
            wait.recv().unwrap();
            idle()
        },
        move || {
            let _ = wake.send(());
        },
        Some(|_, _| panic!("interrupted")),
    )
    .unwrap();
    let first = w.set_window_page(true, false, 3).unwrap();
    let second = w.post(Event::Back).unwrap();
    release.send(()).unwrap();
    rx.recv_timeout(Duration::from_secs(2)).unwrap();
    assert!(
        matches!(&w.drain().notifications[..],[Notification::Stopped{unrun,panicked:true}] if unrun==&[first,second])
    );
    w.request_revision();
    assert_eq!(w.deliver_pending(&mut VecDeque::new()), Err(Verdict::Ended));
    assert!(!w.is_settled());
}

#[test]
fn single_credit_and_missing_window() {
    let w = Worker::start(1, idle, || {}).unwrap();
    assert_eq!(
        w.deliver_pending(&mut VecDeque::new()),
        Err(Verdict::QueueFull)
    );
    w.set_window_page(false, true, 1).unwrap();
    w.turns(0).unwrap();
    assert!(matches!(
        &w.drain().notifications[..],
        [Notification::Verdict {
            verdict: Verdict::AppRefused,
            ..
        }]
    ));
    w.stop_and_join();
}

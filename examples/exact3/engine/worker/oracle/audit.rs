// Run the same tests against the stock worker and the adapter. Only the
// private location used to seed the sequence counter differs.
use super::*;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;
include!("../examples/audit.inc");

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

#[test]
fn paired_requests_and_text_scale() {
    let w = Worker::start_with_window_events(
        3,
        idle,
        || {},
        Some(|_, event| match event {
            WindowEvent::TextScale(scale) if scale == 1.25 => Verdict::Accepted,
            _ => Verdict::AppRefused,
        }),
    )
    .unwrap();
    assert_eq!(w.set_text_scale(1.25), Ok(1));
    w.turns(0).unwrap();
    let (work, tickets) = w.take_requests();
    assert_eq!(work.iter().map(|w| w.capability).collect::<Vec<_>>(), [12; 3]);
    assert_eq!(tickets, [15; 3]);
    assert!(w.take_work().is_empty() && w.take_cancelled().is_empty());
    assert!(matches!(
        &w.drain().notifications[..],
        [Notification::Verdict { sequence: 1, verdict: Verdict::Accepted }]
    ));
    w.stop_and_join();
}

#[test]
fn last_sequence_and_overflow() {
    let (release, wait) = channel();
    let w = Worker::start(2, move || { wait.recv().unwrap(); idle() }, || {}).unwrap();
    w.mailbox.shared.state.lock().unwrap().next = u64::MAX - 1;
    assert_eq!(w.post(Event::Back), Ok(u64::MAX));
    let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| w.post(Event::Back)));
    w.mailbox.shared.state.clear_poison();
    release.send(()).unwrap();
    w.stop_and_join();
    let payload = panic.unwrap_err();
    assert_eq!(payload.downcast_ref::<&str>().copied(), Some("attempt to add with overflow"));
}

#[test]
fn disconnected_synchronous_senders() {
    for turns in [false, true] {
        let (ready, gate) = channel();
        let w = Worker::start(1, move || -> Probe {
            gate.recv().unwrap();
            panic!("constructor interrupted");
        }, || {}).unwrap();
        let m = w.mailbox();
        let closer = std::thread::spawn(move || {
            let start = std::time::Instant::now();
            while m.shared.state.lock().unwrap().queue.is_empty() {
                assert!(start.elapsed() < Duration::from_secs(10));
                std::thread::yield_now();
            }
            ready.send(()).unwrap();
        });
        if turns {
            assert!(matches!(w.turns(0), Err(Verdict::Ended)));
        } else {
            assert!(matches!(w.sync(Question::Sources), Err(Verdict::Ended)));
        }
        closer.join().unwrap();
        w.stop_and_join();
    }
}

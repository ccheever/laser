// Substitute only the effects in the extracted fetch.rs methods.
use super::{driver, json, refuse, view, Refusal, Result};
use std::{cell::RefCell, path::Path, time::Duration};

#[derive(Default)]
struct Script {
    expire: usize,
    clock: usize,
    outcome: u8,
    events: Vec<(u32, u64)>,
}
thread_local! {static SCRIPT:RefCell<Script>=RefCell::default();}
fn effect(op: u32) -> u64 {
    SCRIPT.with(|f| {
        let mut s = f.borrow_mut();
        let status = match op {
            1 => {
                s.clock += 1;
                (s.expire == s.clock) as u64
            }
            2 => (s.outcome == 1) as u64,
            3 => match s.outcome {
                2 => 1,
                3 => 2,
                _ => 0,
            },
            4 => match s.outcome {
                4 => 2,
                5 => 1,
                _ => 0,
            },
            5 => 0,
            _ => unreachable!(),
        };
        s.events.push((op, status));
        status
    })
}
#[derive(Copy, Clone)]
struct Instant;
impl Instant {
    fn now() -> Self {
        Self
    }
    fn checked_duration_since(self, _: Self) -> Option<Duration> {
        (effect(1) == 0).then_some(Duration::from_secs(2))
    }
}
#[derive(Copy, Clone)]
struct Deadline(Instant);
fn io(e: String) -> Refusal {
    refuse("toolchain.io", e)
}
mod thread {
    pub struct Builder;
    impl Builder {
        pub fn new() -> Self {
            Self
        }
        pub fn spawn(self, run: impl FnOnce()) -> Result<(), String> {
            if super::effect(2) != 0 {
                return Err("failed".into());
            }
            run();
            Ok(())
        }
    }
}
mod mpsc {
    pub use mpsc::RecvTimeoutError;
    use std::sync::mpsc::{self, SyncSender};
    pub struct Receiver<T>(mpsc::Receiver<T>);
    pub fn sync_channel<T>(n: usize) -> (SyncSender<T>, Receiver<T>) {
        let (s, r) = mpsc::sync_channel(n);
        (s, Receiver(r))
    }
    impl<T> Receiver<T> {
        pub fn recv_timeout(self, t: super::Duration) -> Result<T, RecvTimeoutError> {
            match super::effect(3) {
                1 => Err(RecvTimeoutError::Timeout),
                2 => Err(RecvTimeoutError::Disconnected),
                _ => self.0.recv_timeout(t),
            }
        }
    }
}
struct Policy {
    allow_loopback_http: bool,
}
impl Policy {
    fn dev_ca_bundle(&self) -> Option<std::path::PathBuf> {
        None
    }
}
struct Download<'a> {
    base: &'a str,
    deadline: Deadline,
    policy: Policy,
}
fn observe(op: &str, kind: &str, n: usize) {
    assert_eq!((op, kind, n), ("read", "test", 1));
    effect(5);
}
mod http {
    use super::*;
    pub fn get_bounded_optional(
        _: &str,
        _: &str,
        _: u64,
        _: Duration,
        _: &'static str,
        _: &'static str,
        _: bool,
        _: Option<&Path>,
    ) -> Result<Option<Vec<u8>>> {
        match effect(4) {
            2 => Err(refuse("http", "failure")),
            1 => Ok(None),
            _ => Ok(Some(vec![1])),
        }
    }
    pub fn get_bounded(
        url: &str,
        label: &str,
        n: u64,
        d: Duration,
        a: &'static str,
        b: &'static str,
        p: bool,
        c: Option<&Path>,
    ) -> Result<Vec<u8>> {
        get_bounded_optional(url, label, n, d, a, b, p, c).map(Option::unwrap)
    }
}
include!("clock_reference.rs");

pub fn cases() {
    for (mode, choices) in [
        (0, &[0u8, 1, 2, 3, 4][..]),
        (1, &[0, 4]),
        (2, &[0, 4, 5]),
        (3, &[0]),
    ] {
        let clocks = match mode {
            0 => 3,
            3 => 1,
            _ => 2,
        };
        for expire in 0..=clocks {
            for &outcome in choices {
                SCRIPT.with(|s| {
                    *s.borrow_mut() = Script {
                        expire,
                        outcome,
                        ..Default::default()
                    }
                });
                let d = Deadline(Instant);
                let url = Download {
                    base: "https://a",
                    deadline: d,
                    policy: Policy {
                        allow_loopback_http: false,
                    },
                };
                let got = match mode {
                    0 => d.run("obj", move || {
                        if outcome == 4 {
                            Err(refuse("worker", "failure"))
                        } else {
                            Ok(())
                        }
                    }),
                    1 => url.get("obj", 1, "test", "missing", "bounds").map(drop),
                    2 => url
                        .get_optional("obj", 1, "test", "missing", "bounds")
                        .map(drop),
                    _ => d.remaining("obj").map(drop),
                };
                let events = SCRIPT.with(|s| s.borrow().events.clone());
                let mut replies = events.iter();
                let tag = driver::deadline(mode, |op, _| {
                    let &(expected, status) = replies.next().unwrap();
                    assert_eq!(expected, op, "mode {mode} {expire} {outcome}");
                    status
                });
                assert!(replies.next().is_none());
                let answer = match tag {
                    0 if mode == 0 && outcome == 4 => Err(refuse("worker", "failure")),
                    0 => Ok(()),
                    10 => Err(refuse("http", "failure")),
                    _ => Err(driver::deadline_failure(tag, "obj", "failed")),
                };
                assert_eq!(view(got), view(answer), "mode {mode} {expire} {outcome}");
                println!("{}", json!(["deadline", mode, events, tag]));
            }
        }
    }
}

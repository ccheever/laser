use super::{driver, json, refuse, view, Refusal, Result};
use std::{cell::RefCell, path::Path, time::Duration};
#[derive(Default, Debug, PartialEq, Clone)]
struct Script {
    stop: u32,
    events: Vec<u32>,
    config: Option<[u64; 3]>,
}
thread_local! {static STATE:RefCell<Script>=RefCell::default();}
fn effect(op: u32) -> Result<()> {
    STATE.with(|s| {
        let mut m = s.borrow_mut();
        m.events.push(op);
        if m.stop == op {
            return Err(refuse("fixture", format!("stop at {op}")));
        }
        Ok(())
    })
}
fn get(cfg: [u64; 3]) -> Result<()> {
    STATE.with(|s| s.borrow_mut().config = Some(cfg));
    effect(5)
}
fn validate_origin_url(_: &str, _: bool) -> Result<()> {
    effect(1)
}
#[derive(Clone, Copy)]
struct Instant;
impl Instant {
    fn now() -> Self {
        Self
    }
    fn checked_add(self, _: Duration) -> Option<Self> {
        effect(2).ok().map(|_| self)
    }
}
#[derive(Clone, Copy)]
struct Deadline(Instant);
impl Deadline {
    fn remaining(&self, _: &str) -> Result<Duration> {
        effect(4)?;
        Ok(Duration::from_nanos(77))
    }
}
fn build_tls_config(_: Option<&Path>, _: &str, _: Deadline) -> Result<Builder> {
    effect(3)?;
    Ok(Builder::default())
}
fn map_error(err: Refusal, _: &str, _: &str) -> Refusal {
    err
}
#[derive(Default)]
struct Builder([u64; 3]);
mod ureq {
    pub struct Agent;
    impl Agent {
        pub fn config_builder() -> super::Builder {
            super::Builder([0, u64::MAX, 7])
        }
    }
    pub mod tls {
        pub struct TlsConfig;
        pub enum RootCerts {
            PlatformVerifier,
        }
        impl TlsConfig {
            pub fn builder() -> super::super::Builder {
                super::super::effect(3).unwrap();
                super::super::Builder::default()
            }
        }
    }
}
impl Builder {
    fn root_certs(self, _: ureq::tls::RootCerts) -> Self {
        self
    }
    fn proxy(mut self, value: Option<()>) -> Self {
        assert!(value.is_none());
        self.0[2] &= !4;
        self
    }
    fn max_redirects(mut self, n: u64) -> Self {
        self.0[1] = n;
        self
    }
    fn max_redirects_will_error(mut self, b: bool) -> Self {
        if !b {
            self.0[2] &= !1
        }
        self
    }
    fn http_status_as_error(mut self, b: bool) -> Self {
        if !b {
            self.0[2] &= !2
        }
        self
    }
    fn bound(mut self, d: Option<Duration>, bit: u64) -> Self {
        if d == Some(Duration::from_nanos(77)) {
            self.0[0] |= bit;
        }
        self
    }
    fn timeout_global(self, d: Option<Duration>) -> Self {
        self.bound(d, 1)
    }
    fn timeout_connect(self, d: Option<Duration>) -> Self {
        self.bound(d, 2)
    }
    fn timeout_recv_response(self, d: Option<Duration>) -> Self {
        self.bound(d, 4)
    }
    fn timeout_recv_body(self, d: Option<Duration>) -> Self {
        self.bound(d, 8)
    }
    fn tls_config(self, _: Builder) -> Self {
        self
    }
    fn build(self) -> Self {
        self
    }
    fn new_agent(self) -> Self {
        self
    }
    fn get(self, _: &str) -> Self {
        self
    }
    fn call(self) -> Result<Self> {
        get(self.0)?;
        Ok(self)
    }
    fn finish(&mut self) -> Result<Option<Vec<u8>>> {
        effect(6)?;
        Ok(STATE.with(|s| {
            if s.borrow().stop == 7 {
                None
            } else {
                Some(vec![1, 2])
            }
        }))
    }
}
include!("attempt_reference.rs");
pub fn cases() {
    for optional in [true, false] {
        for url in ["https://example.org/data", "http://127.0.0.1/a"] {
            for stop in 0..8 {
                if stop == 3 && url.starts_with("http://") {
                    continue;
                }
                let timeout = Duration::from_secs(2);
                let reset = || {
                    STATE.with(|f| {
                        *f.borrow_mut() = Script {
                            stop,
                            ..Default::default()
                        }
                    })
                };
                let trace = || STATE.with(|f| f.borrow().clone());
                reset();
                let reference = view(if optional {
                    get_bounded_optional(url, "obj", 42, timeout, "missing", "bounds", true, None)
                } else {
                    get_bounded(url, "obj", 42, timeout, "missing", "bounds", true, None).map(Some)
                });
                let expected = trace();
                reset();
                let answer = view(driver::attempt(optional, "obj", "missing", |op, cfg| {
                    match op {
                        2 => effect(2).map_err(|_| {
                            refuse("toolchain.origin-timeout", driver::reason(22, 0, "obj"))
                        })?,
                        5 => get(cfg.try_into().unwrap())?,
                        6 => return Builder::default().finish(),
                        _ => effect(op)?,
                    }
                    Ok(None)
                }));
                assert_eq!(expected, trace());
                assert_eq!(reference, answer);
                let tag = match &reference {
                    Ok(Some(_)) => 0,
                    Ok(None) => 1,
                    Err(("missing", _, _)) => 3,
                    Err(_) => 10,
                };
                let reason = reference
                    .as_ref()
                    .err()
                    .map(|v| v.1.as_str())
                    .unwrap_or_default();
                println!(
                    "{}",
                    json!([
                        "attempt",
                        optional,
                        stop,
                        expected.events,
                        expected.config,
                        tag,
                        reason
                    ])
                );
            }
        }
    }
}

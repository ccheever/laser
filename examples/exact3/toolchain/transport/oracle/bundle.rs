use super::{driver, json, refuse, view, Result};
use std::{
    cell::RefCell,
    collections::VecDeque,
    io::{self, ErrorKind, Read},
    path::Path,
    time::Duration,
};
type Event = (u32, u32, u32);
#[derive(Default)]
struct Fixture {
    plan: VecDeque<(u32, u32)>,
    log: Vec<Event>,
    pos: usize,
}
thread_local! {static FIX: RefCell<Fixture>=RefCell::default();}
fn record(op: u32, state: u32, n: u32) {
    FIX.with(|f| {
        let mut s = f.borrow_mut();
        if op == 2 && state == 0 && n > 0 {
            if let Some((2, 0, prev)) = s.log.last_mut() {
                if *prev > 0 {
                    *prev += n;
                    return;
                }
            }
        }
        s.log.push((op, state, n));
    });
}
struct File;
impl Drop for File {
    fn drop(&mut self) {
        record(6, 0, 0)
    }
}
fn open(path: &Path) -> std::result::Result<File, String> {
    let bad = path == Path::new("missing");
    record(1, bad as u32, 0);
    if bad {
        Err("not found".into())
    } else {
        Ok(File)
    }
}
impl Read for &File {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        let (state, n) = FIX.with(|f| {
            let mut s = f.borrow_mut();
            let (state, left) = s.plan.pop_front().unwrap_or_default();
            if state != 0 {
                return (state, 0);
            }
            let n = left.min(b.len() as u32);
            if n < left {
                s.plan.push_front((0, left - n));
            }
            let cert = b"-----BEGIN CERTIFICATE-----\nYQ==\n-----END CERTIFICATE-----\n";
            for v in &mut b[..n as usize] {
                *v = cert.get(s.pos).copied().unwrap_or(b' ');
                s.pos += 1;
            }
            (0, n)
        });
        record(2, state, n);
        match state {
            0 => Ok(n as usize),
            1 => Err(io::Error::other("read fixture")),
            2 => Err(ErrorKind::Interrupted.into()),
            3 => Err(ErrorKind::WouldBlock.into()),
            _ => unreachable!(),
        }
    }
}
impl Read for File {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        (&*self).read(b)
    }
}
struct Deadline;
impl Deadline {
    fn remaining(&self, object: &str) -> Result<Duration> {
        let (state, n) = FIX.with(|f| f.borrow_mut().plan.pop_front().unwrap());
        record(3, state, n);
        if state == 1 {
            return Err(Self::expired(object));
        }
        Ok(Duration::from_nanos(n.into()))
    }
}
mod thread {
    pub fn sleep(d: super::Duration) {
        super::record(4, 0, d.as_nanos().try_into().unwrap());
    }
}
include!("bundle_reference.rs");

fn compare(p: &str, plan: &[(u32, u32)]) {
    let path = Path::new(p);
    let reset = || {
        FIX.with(|f| {
            *f.borrow_mut() = Fixture {
                plan: plan.iter().copied().collect(),
                ..Default::default()
            }
        })
    };
    let log = || FIX.with(|f| f.borrow().log.clone());
    reset();
    let original = view(read_ca_bundle(path, "ca", "fix", Deadline));
    let events = log();
    reset();
    let k = view(driver::bundle(
        "ca",
        "fix",
        || open(path),
        || Deadline.remaining("ca"),
        thread::sleep,
    ).map(|v| v.iter().map(<[u8]>::to_vec).collect::<Vec<_>>()));
    assert_eq!(original, k, "{plan:?}");
    assert_eq!(events, log(), "{plan:?}");
    let (tag, reason, detail) = match &original {
        Ok(v) => {
            assert_eq!(v, &[b"a".to_vec()]);
            (0, "", "")
        }
        Err((code, reason, fix)) => {
            if *code == "toolchain.origin-timeout" {
                assert_eq!(fix, &None);
                (4, reason.as_str(), "")
            } else {
                assert_eq!(*code, "toolchain.origin-tls");
                assert_eq!(fix.as_deref(), Some("fix"));
                if reason.contains("cannot open") {
                    (1, reason.as_str(), "not found")
                } else if reason.contains("cannot read") {
                    (2, reason.as_str(), "read fixture")
                } else if reason.contains("larger than") {
                    (3, reason.as_str(), "")
                } else {
                    (5, reason.as_str(), reason.strip_prefix("ca: ").unwrap())
                }
            }
        }
    };
    println!("{}", json!(["bundle", events, tag, reason, detail]))
}

pub fn cases() {
    compare("missing", &[]);
    for n in [
        0, 1, 29, 58, 59, 60, 65535, 65536, 65537, 4194303, 4194304, 4194305, 4194306,
    ] {
        compare("ca", &[(0, n)]);
    }
    for err in [1, 2, 3] {
        for start in [0, 31, 59] {
            let mut plan = vec![];
            if start > 0 {
                plan.push((0, start));
            }
            plan.push((err, 0));
            if err == 3 {
                plan.push((1, 0));
            }
            plan.push((0, 64));
            compare("ca", &plan);
        }
    }
    for ns in [0, 1, 4_999_999, 5_000_000, 5_000_001, 500_000_000] {
        for last in [0, 1, 3] {
            compare(
                "ca",
                &[
                    (0, 9),
                    (3, 0),
                    (0, ns),
                    (2, 0),
                    (0, 6),
                    (3, 0),
                    (0, ns),
                    (last, 64),
                    (1, 0),
                ],
            );
        }
    }
}

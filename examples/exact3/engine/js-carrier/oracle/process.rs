// Run Deadline::output unchanged with deterministic OS completions.
use std::{cell::RefCell, io, time::Duration};
#[derive(Default)]
struct Trace {
    ops: Vec<(u32, u32)>,
    fail: u32,
    cleanup: u32,
    polls: u32,
    files: u32,
}
thread_local! {static LOG:RefCell<Trace>=RefCell::default();}
fn record(op: u32) -> io::Result<bool> {
    LOG.with_borrow_mut(|t| {
        let failed = op == t.fail || op == t.cleanup;
        let pending = op == 8 && t.polls > 0;
        if pending {
            t.polls -= 1
        }
        t.ops.push((
            op,
            if failed {
                1
            } else if pending {
                2
            } else {
                0
            },
        ));
        if failed {
            Err(io::Error::other(op.to_string()))
        } else {
            Ok(pending)
        }
    })
}

#[allow(unused_imports)]
mod reference {
    use super::record;
    mod std {
        pub use ::std::io;
        pub mod time {
            pub use ::std::time::Duration;
            pub struct Instant;
            impl Instant {
                pub fn now() -> Self {
                    Self
                }
                pub fn elapsed(&self) -> Duration {
                    let op = crate::LOG.with_borrow(|t| if t.ops.is_empty() { 1 } else { 7 });
                    Duration::from_secs(u64::from(crate::record(op).is_err()))
                }
            }
        }
        pub mod thread {
            pub fn sleep(d: ::std::time::Duration) {
                assert_eq!(d.as_millis(), 5);
                crate::record(9).unwrap();
            }
        }
        pub mod process {
            use crate::{io, record};
            pub struct Command;
            pub struct Output {
                pub status: i32,
                pub stdout: Vec<u8>,
                pub stderr: Vec<u8>,
            }
            pub struct Stdio(pub u32);
            impl Stdio {
                pub fn null() -> Self {
                    Self(0)
                }
            }
            impl Command {
                pub fn stdin(&mut self, s: Stdio) -> &mut Self {
                    assert_eq!(s.0, 0);
                    self
                }
                pub fn stdout(&mut self, s: Stdio) -> &mut Self {
                    assert_eq!(s.0, 2);
                    self
                }
                pub fn stderr(&mut self, s: Stdio) -> &mut Self {
                    assert_eq!(s.0, 3);
                    self
                }
                pub fn spawn(&self) -> io::Result<Self> {
                    record(6)?;
                    Ok(Self)
                }
                pub fn try_wait(&self) -> io::Result<Option<i32>> {
                    Ok((!record(8)?).then_some(123))
                }
                pub fn kill(&self) -> io::Result<bool> {
                    record(10)
                }
                pub fn wait(&self) -> io::Result<bool> {
                    record(11)
                }
            }
        }
    }
    mod tempfile {
        use super::{io, record, SeekFrom, Stdio};
        pub struct File(u32);
        pub fn tempfile() -> io::Result<File> {
            let n = crate::LOG.with_borrow_mut(|t| {
                t.files += 1;
                t.files + 1
            });
            record(n)?;
            Ok(File(n))
        }
        impl File {
            pub fn try_clone(&self) -> io::Result<Stdio> {
                record(self.0 + 2)?;
                Ok(Stdio(self.0))
            }
            pub fn seek(&self, pos: SeekFrom) -> io::Result<bool> {
                assert_eq!(pos, SeekFrom::Start(0));
                record(self.0 + 10)
            }
            pub fn read_to_end(&self, dst: &mut Vec<u8>) -> io::Result<()> {
                record(self.0 + 12)?;
                dst.push(self.0 as u8);
                Ok(())
            }
        }
    }
    include!(concat!(
        env!("RUST_TREE"),
        "/engine/js-carrier/src/deadline.rs"
    ));
    pub fn run() -> io::Result<()> {
        let d = Deadline::new(Duration::from_secs(1));
        let r = d.output(&mut Command)?;
        assert_eq!((r.status, r.stdout, r.stderr), (123, vec![2], vec![3]));
        Ok(())
    }
}
fn main() {
    for fail in (0..=8).chain(12..=15) {
        for cleanup in [0, 10, 11] {
            if cleanup != 0 && !matches!(fail, 7 | 8) {
                continue;
            }
            for polls in [0, 2] {
                LOG.set(Trace {
                    fail,
                    cleanup,
                    polls,
                    ..Trace::default()
                });
                let result = reference::run();
                let t = LOG.take();
                let mut error = 0;
                for (op, code) in t.ops {
                    if code == 1 {
                        error = op
                    }
                    print!("{op}/{code} ");
                }
                if let Err(e) = result {
                    if matches!(error, 1 | 7) {
                        assert_eq!(e.kind(), io::ErrorKind::TimedOut);
                        assert_eq!(e.to_string(), "app.ts bundle deadline expired");
                    } else {
                        assert_eq!(e.to_string(), error.to_string())
                    }
                    println!("17/{error}");
                } else {
                    println!("16/0")
                }
            }
        }
    }
}

use std::{
    cell::RefCell,
    io,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, RwLock,
    },
    time::Duration,
};
mod k {
    include!("abi/manual.rs");
}
#[derive(Default)]
struct Script {
    fault: u32,
    attempt: u32,
    index: usize,
    trace: Vec<String>,
    plan: Vec<usize>,
    poll: Vec<u8>,
}
thread_local! {static CURRENT:RefCell<Script>=RefCell::default();}
fn with<T>(f: impl FnOnce(&mut Script) -> T) -> T {
    CURRENT.with(|s| f(&mut s.borrow_mut()))
}
fn record(text: impl Into<String>) {
    with(|s| s.trace.push(text.into()))
}
fn fail(code: u32) -> bool {
    with(|s| s.fault == code)
}
fn check(code: u32) -> io::Result<()> {
    if fail(code) {
        Err(io::Error::other("offline"))
    } else {
        Ok(())
    }
}
struct SystemTime;
const UNIX_EPOCH: () = ();
impl SystemTime {
    fn now() -> Self {
        Self
    }
    fn duration_since(&self, _: ()) -> io::Result<Duration> {
        check(5)?;
        Ok(Duration::from_millis(123456789))
    }
}
struct TcpListener(u16);
impl TcpListener {
    fn bind((addr, port): (&str, u16)) -> io::Result<Self> {
        record(format!("bind {addr} {port}"));
        let n = with(|s| {
            s.attempt += 1;
            s.attempt
        });
        if fail(1) || n <= with(|s| s.fault.saturating_sub(10)) {
            return Err(io::Error::other("busy"));
        }
        Ok(Self(if port == 0 { 4321 } else { port }))
    }
    fn port(&self) -> u16 {
        self.0
    }
    fn local_addr(&self) -> io::Result<&Self> {
        record("addr");
        check(2)?;
        Ok(self)
    }
    fn set_nonblocking(&self, b: bool) -> io::Result<()> {
        record(format!("nb {b}"));
        check(3)
    }
    fn accept(&self) -> io::Result<(Stream, ())> {
        record("accept");
        if with(|s| s.index == 4) {
            return Err(io::Error::other("busy"));
        }
        Ok((Stream, ()))
    }
}
struct Stream;
impl Stream {
    fn set_nonblocking(&self, b: bool) -> io::Result<()> {
        record(format!("stream {b}"));
        Ok(())
    }
    fn set_write_timeout(&self, d: Option<Duration>) -> io::Result<()> {
        record(format!("timeout {d:?}"));
        Ok(())
    }
}
struct Stop;
struct Wake;
impl Drop for Wake {
    fn drop(&mut self) {
        record("wake")
    }
}
fn shutdown_pair() -> io::Result<(Stop, Wake)> {
    record("pair");
    check(4)?;
    Ok((Stop, Wake))
}
mod thread {
    use super::*;
    pub struct JoinHandle<T>(pub T);
    impl JoinHandle<()> {
        pub fn join(self) -> io::Result<()> {
            record("join");
            Ok(())
        }
    }
    pub fn spawn(_f: impl FnOnce()) -> JoinHandle<()> {
        record("worker");
        JoinHandle(())
    }
    pub fn sleep(d: Duration) {
        record(format!("sleep {d:?}"))
    }
    pub struct Builder;
    impl Builder {
        pub fn new() -> Self {
            Builder
        }
        pub fn spawn(&self, f: impl FnOnce() + 'static) -> io::Result<()> {
            record("start");
            if fail(1) {
                return Err(io::Error::other("full"));
            }
            if fail(2) {
                HELD.with(|v| v.borrow_mut().push(Box::new(f)))
            } else {
                f()
            }
            Ok(())
        }
    }
}
use thread::JoinHandle;
thread_local! {static HELD:RefCell<Vec<Box<dyn FnOnce()>>>=RefCell::default();}
mod rustix {
    pub mod io {
        #[derive(PartialEq)]
        pub enum Errno {
            INTR,
            Other,
        }
        pub fn retry_on_intr(mut f: impl FnMut() -> Result<(), Errno>) -> Result<(), Errno> {
            loop {
                match f() {
                    Err(Errno::INTR) => continue,
                    other => return other,
                }
            }
        }
    }
}
struct PollFd(bool);
struct PollFlags;
impl PollFlags {
    const IN: u8 = 1;
}
impl PollFd {
    fn new<T>(_: &T, _: u8) -> Self {
        Self(false)
    }
    fn revents(&self) -> &Self {
        self
    }
    fn is_empty(&self) -> bool {
        !self.0
    }
}
fn poll(fds: &mut [PollFd], _: Option<()>) -> Result<(), rustix::io::Errno> {
    let v = with(|s| {
        s.index += 1;
        s.poll.get(s.index - 1).copied().unwrap_or(2)
    });
    record(format!("poll {v}"));
    fds[1].0 = v == 3;
    match v {
        1 => Err(rustix::io::Errno::INTR),
        2 => Err(rustix::io::Errno::Other),
        _ => Ok(()),
    }
}
mod fs {
    use super::*;
    pub struct Entry(PathBuf);
    impl Entry {
        pub fn path(&self) -> PathBuf {
            self.0.clone()
        }
        pub fn file_name(&self) -> std::ffi::OsString {
            self.0.file_name().unwrap().to_owned()
        }
    }
    pub fn read_dir(root: &Path) -> io::Result<std::vec::IntoIter<io::Result<Entry>>> {
        record(format!("list {}", root.display()));
        check(6)?;
        let mut entries: Vec<_> = [
            "run-0-1",
            "run-+42-7",
            "run-3",
            "run--",
            "run-4294967296",
            "run-4294967295-",
            "run-002-1",
            "other",
            "run-x",
        ]
        .iter()
        .map(|s| Ok(Entry(root.join(s))))
        .collect();
        entries.push(Err(io::Error::other("bad entry")));
        entries.push(Ok(Entry(
            root.join(format!("run-{}-8", std::process::id())),
        )));
        Ok(entries.into_iter())
    }
    pub fn create_dir_all(p: &Path) -> io::Result<()> {
        record(format!("create {}", p.display()));
        check(7)
    }
    pub fn remove_dir_all(p: impl AsRef<Path>) -> io::Result<()> {
        record(format!("remove {}", p.as_ref().display()));
        check(8)
    }
}
fn pid_alive(pid: u32) -> bool {
    record(format!("probe {pid}"));
    pid % 2 == 0
}
#[derive(Clone, Debug)]
struct RouteRow(PathBuf);
fn read_routes(dir: &Path) -> Vec<RouteRow> {
    record(format!("routes {}", dir.display()));
    vec![RouteRow(dir.to_owned())]
}
#[derive(PartialEq)]
enum Verdict {
    Pass,
    Fail,
}
struct Envelope {
    verdict: Verdict,
    findings: Vec<String>,
    text: String,
}
mod exact_static_web {
    use super::*;
    #[derive(Default)]
    pub struct DevSession(usize);
    pub struct Build {
        pub app: PathBuf,
        pub out: PathBuf,
        pub development: bool,
        pub fragment: Option<()>,
    }
    impl DevSession {
        pub fn build_observed(&mut self, b: &Build) -> (Envelope, Vec<PathBuf>) {
            record(format!(
                "build {} {} {} {:?}",
                b.app.display(),
                b.out.display(),
                b.development,
                b.fragment
            ));
            let v = with(|s| s.plan[self.0]);
            self.0 += 1;
            (
                Envelope {
                    verdict: if v % 2 == 0 {
                        Verdict::Fail
                    } else {
                        Verdict::Pass
                    },
                    findings: (0..v / 2).map(|i| format!("warning {i}")).collect(),
                    text: format!("summary {}", self.0),
                },
                vec![b.out.join("source")],
            )
        }
    }
}
mod exact_diag {
    pub fn render(s: &String) -> String {
        super::record(format!("render {s}"));
        s.clone()
    }
}
mod render {
    pub use super::exact_diag::render as dev_diagnostic;
}
fn render_error_page(s: &str) -> String {
    record(format!("page {s}"));
    format!("err {s}")
}
fn response_bytes(n: usize, mut f: impl FnMut(&mut [u8]) -> i64) -> Vec<u8> {
    let mut bytes = vec![0; n];
    let m = f(&mut bytes);
    assert!(m >= 0);
    bytes.truncate(m as usize);
    bytes
}
fn write_response(
    _: &mut Stream,
    code: u16,
    reason: &str,
    mime: &str,
    b: &[u8],
    _: Option<&str>,
    head: bool,
) {
    assert_eq!(
        (reason, mime),
        ("Service Unavailable", "text/plain; charset=utf-8")
    );
    record(format!("write {code} {b:?} {head}"))
}
fn send_response(_: &mut Stream, code: u16, mime: u32, b: &[u8], _: Option<&str>, head: bool) {
    assert_eq!(mime, 13);
    record(format!("write {code} {b:?} {head}"))
}
const MAX_CONNECTIONS: usize = 32;
mod old {
    use super::*;
    include!("old_live.rs");
    include!("run_live.rs");
}
mod new {
    use super::*;
    include!("ad_live.rs");
    include!("run_live.rs");
}
fn main() {
    let mut count = 0;
    let plans: &[&[usize]] = &[
        &[],
        &[0],
        &[1],
        &[0, 1, 2, 3, 4, 5, 1, 0, 1],
        &[5, 5, 5, 5, 0, 1],
    ];
    if let Some(arm) = std::env::args().nth(1) {
        let start = std::time::Instant::now();
        let mut sum = 0;
        for _ in 0..500 {
            let trace = if arm == "k" {
                new::run(0, None, plans[3])
            } else {
                old::run(0, None, plans[3])
            };
            sum += std::hint::black_box(trace).len()
        }
        println!("{} {sum}", start.elapsed().as_nanos());
        return;
    }
    for fault in [0, 1, 2, 3, 4, 5, 6, 7, 8, 11, 109, 110] {
        for port in [None, Some(0), Some(8080), Some(65535)] {
            for plan in plans {
                assert_eq!(
                    old::run(fault, port, plan),
                    new::run(fault, port, plan),
                    "{fault} {port:?} {plan:?}"
                );
                count += 1
            }
        }
    }
    for fault in 0..3 {
        for poll in [vec![], vec![3], vec![1, 1, 0, 0, 1, 3], vec![0; 40]] {
            assert_eq!(old::listen(fault, &poll), new::listen(fault, &poll));
            count += 1
        }
    }
    assert_eq!(count, 252);
    println!("{count}")
}

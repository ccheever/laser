use exact_diag::{ids, Applicability, Diagnostic, Fix};
use exact_op::{Arg, Outcome, Request, Verdict};
use serde_json::{json, Value};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    time::Duration,
};
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
#[derive(Default)]
struct Job {
    fault: u32,
    trace: Vec<String>,
    keys: Vec<u8>,
    now: u64,
}
thread_local! {static JOB:RefCell<Job>=RefCell::default();}
fn with<T>(f: impl FnOnce(&mut Job) -> T) -> T {
    JOB.with(|x| f(&mut x.borrow_mut()))
}
fn record(x: impl Into<String>) {
    with(|j| j.trace.push(x.into()))
}
fn is(n: u32) -> bool {
    with(|j| j.fault == n)
}
fn effect(s: &str, n: u32) -> Result<(), String> {
    record(s);
    if is(n) {
        Err(format!("bad {s}"))
    } else {
        Ok(())
    }
}
macro_rules! eprintln{($($a:tt)*)=>{record(format!($($a)*))}}
#[derive(Clone, Copy)]
struct Instant(u64);
impl Instant {
    fn now() -> Self {
        Self(with(|j| j.now))
    }
    fn elapsed(self) -> Duration {
        Duration::from_millis(with(|j| j.now) - self.0)
    }
}
const UNIX_EPOCH: () = ();
struct SystemTime;
impl SystemTime {
    fn now() -> Self {
        Self
    }
    fn duration_since(&self, _: ()) -> Result<Duration, ()> {
        Ok(Duration::from_millis(123))
    }
}
mod io {
    pub use std::io::ErrorKind;
    pub struct In;
    pub fn stdin() -> In {
        In
    }
    impl In {
        pub fn read(&mut self, d: &mut [u8]) -> std::io::Result<usize> {
            let k = super::with(|j| {
                j.now += 100;
                j.keys.pop().unwrap_or(b'q')
            });
            super::record(format!("key {k}"));
            if k == 255 {
                return Err(ErrorKind::Interrupted.into());
            }
            if k == 0 {
                return Ok(0);
            }
            d[0] = k;
            Ok(1)
        }
    }
}
mod thread {
    pub fn sleep(_: super::Duration) {
        panic!("unexpected headless poll")
    }
}
mod fs {
    pub fn remove_dir_all(dir: &super::Path) -> Result<(), ()> {
        super::record(format!("delete {}", dir.display()));
        Ok(())
    }
}
mod exact_macos {
    pub mod build {
        pub fn build_or_stamp_dev_host(
            _: &super::super::Path,
            cache: &super::super::Path,
        ) -> Result<(), String> {
            super::super::effect(&format!("build {}", cache.display()), 2)
        }
    }
}
mod exact_static_web {
    use super::*;
    pub struct Build {
        pub app: PathBuf,
        pub out: PathBuf,
        pub development: bool,
        pub fragment: Option<()>,
    }
    pub struct Product {
        pub verdict: Verdict,
        pub text: String,
        pub findings: Vec<Diagnostic>,
    }
    pub fn build_unmeasured(b: &Build) -> Product {
        record(format!(
            "build {} {} {} {:?}",
            b.app.display(),
            b.out.display(),
            b.development,
            b.fragment
        ));
        let mut findings = vec![];
        if is(4) {
            for s in ["first", "last"] {
                findings.push(Diagnostic::new(ids::DEV_REFUSED, s))
            }
        }
        Product {
            verdict: if is(3) || is(4) {
                Verdict::Findings
            } else {
                Verdict::Pass
            },
            text: "empty".to_string(),
            findings,
        }
    }
}
mod render {
    pub use exact_diag::render as dev_diagnostic;
}
struct HumanSimulator {
    udid: String,
    name: String,
    runtime: String,
}
impl HumanSimulator {
    fn os_label(&self) -> String {
        "iOS 19".into()
    }
}
fn dev_os_label(s: &HumanSimulator) -> String {
    s.os_label()
}
fn resolve_simulator_noninteractive(_: &Path, arg: Option<&str>) -> Result<HumanSimulator, String> {
    effect(&format!("select {arg:?}"), 5)?;
    Ok(HumanSimulator {
        udid: "xyz".into(),
        name: "π \"phone\"".into(),
        runtime: "\n".into(),
    })
}
struct IosRunner {
    active_sim: Option<HumanSimulator>,
}
impl IosRunner {
    fn new(_: PathBuf) -> Self {
        record("ios");
        Self { active_sim: None }
    }
    fn launch(
        &mut self,
        arg: Option<&str>,
        pick: bool,
        _: &mut Option<TerminalGuard>,
    ) -> Result<(), String> {
        effect(&format!("ios {arg:?} {pick}"), 7)?;
        self.active_sim = Some(resolve_simulator_noninteractive(Path::new("."), arg)?);
        Ok(())
    }
    fn is_active(&self) -> bool {
        self.active_sim.is_some()
    }
    fn stop_logs(&mut self) {
        record("stop logs")
    }
    fn toggle_logs(&mut self) -> Result<(), String> {
        effect("logs", 8)
    }
    fn reload(&mut self) -> Result<(), String> {
        effect("reload ios", 9)
    }
}
struct MacosRunner(bool, u64);
impl MacosRunner {
    fn new(_: PathBuf) -> Self {
        record("mac");
        Self(false, 0)
    }
    fn is_active(&self) -> bool {
        self.0
    }
    fn launch(&mut self, _: &mut InputWatch) -> Result<(), String> {
        self.0 = true;
        self.1 += 1;
        effect("launch mac", 10)
    }
    fn reload(&mut self, _: &mut InputWatch) -> Result<(), String> {
        self.1 += 1;
        effect("reload mac", 11)
    }
    fn stop(&mut self) {
        record("stop mac")
    }
    fn rebuilds(&self) -> u64 {
        self.1
    }
}
mod server {
    use super::*;
    pub fn run_name() -> String {
        format!("{}-123", std::process::id())
    }
    pub struct BuildOutcome {
        pub source_paths: Vec<PathBuf>,
        pub revision: String,
        pub passed: bool,
        pub warnings: Vec<String>,
        pub summary: String,
    }
    pub struct DevServer(pub u64);
    impl DevServer {
        pub fn bind(_: PathBuf, port: Option<u16>) -> Result<Self, String> {
            effect(&format!("bind {port:?}"), 6)?;
            Ok(Self(0))
        }
        pub fn url(&self) -> String {
            "http://127.0.0.1:3123/".to_string()
        }
        pub fn rebuild(&mut self) -> BuildOutcome {
            self.0 += 1;
            record("rebuild");
            BuildOutcome {
                source_paths: vec![],
                revision: self.0.to_string(),
                passed: !is(12),
                warnings: vec!["warn1".into(), "warn2".into()],
                summary: "err".into(),
            }
        }
        pub fn shutdown(&mut self) {
            record("shutdown")
        }
        pub fn rebuilds(&self) -> u64 {
            self.0
        }
    }
}
use server::DevServer;
mod terminal {
    pub fn interactive_tty() -> bool {
        super::record("tty");
        !super::is(1)
    }
    pub struct TerminalGuard;
    impl TerminalGuard {
        pub fn enter() -> Result<Self, String> {
            super::effect("enter", 13)?;
            Ok(Self)
        }
        pub fn is_raw(&self) -> bool {
            !super::is(14)
        }
        pub fn restore(&mut self) {
            super::record("restore")
        }
    }
}
use terminal::TerminalGuard;
enum SourceTarget {
    Web,
}
struct InputWatch;
impl InputWatch {
    fn new(_: &Path) -> Self {
        record("watch");
        Self
    }
    fn watch_macos(&mut self) {
        record("watch mac")
    }
    fn observe(&mut self, _: SourceTarget, _: Vec<PathBuf>, ok: bool) {
        record(format!("observe {ok}"))
    }
    fn rebuild(&mut self, manual: bool, mut f: impl FnMut(&mut Self)) {
        record(format!("poll {manual}"));
        if manual || !is(15) {
            f(self)
        }
    }
}
fn open_browser(url: &str) {
    record(format!("open {url}"))
}
mod old {
    use super::*;
    include!("old_cmd.rs");
}
mod new {
    use super::*;
    include!("ad_cmd.rs");
}
fn run(ad: bool, r: &Request, fault: u32, keys: &[u8]) -> (Vec<String>, serde_json::Value) {
    with(|j| {
        *j = Job {
            fault,
            keys: keys.iter().rev().copied().collect(),
            ..Job::default()
        }
    });
    let o = if ad { new::run(r) } else { old::run(r) };
    (
        with(|j| std::mem::take(&mut j.trace)),
        json!([o.text, o.result, o.findings, o.next]),
    )
}
fn request(home: &Path, host: Option<&'static str>, flags: u32) -> Request {
    Request {
        verb: "dev",
        host,
        target: None,
        flags: [
            ("once", flags & 1 != 0),
            ("pick", flags & 2 != 0),
            ("no-interactive", flags & 4 != 0),
            ("json", flags & 8 != 0),
        ]
        .into(),
        args: [
            ("port", Some(Arg::Integer(3123))),
            ("sim", Some(Arg::String("phone".into()))),
        ]
        .into(),
        argv: vec![],
        cwd: home.to_path_buf(),
    }
}
fn main() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    std::fs::write(root.join("app.contract"), "app").unwrap();
    let keys = b"w?miIlr\x00\x00\x00waq";
    if let Some(arm) = std::env::args().nth(1) {
        let r = request(root, Some("macos"), 0);
        let start = std::time::Instant::now();
        let mut sum = 0;
        for _ in 0..1000 {
            let (trace, o) = run(arm == "k", &r, 0, keys);
            sum += trace.len() + std::hint::black_box(o.to_string()).len();
        }
        println!("{} {sum}", start.elapsed().as_nanos());
        return;
    }
    let mut count = 0;
    let mut compare = |r: &Request, fault: u32, keys: &[u8]| {
        let a = run(false, r, fault, keys);
        let b = run(true, r, fault, keys);
        assert_eq!(a, b, "{fault} {:?} {:?}", r.host, r.flags);
        count += 1;
    };
    for host in [None, Some("ios"), Some("macos"), Some("web"), Some("other")] {
        compare(&request(&root.join("absent"), host, 0), 0, keys);
        for flags in 0..16 {
            let r = request(root, host, flags);
            if flags & 3 == 0 && flags & 12 != 0 {
                continue;
            }
            for fault in 0..16 {
                if flags & 1 == 0 && (fault == 13 || fault == 14 || (fault == 1 && flags & 2 == 0))
                {
                    continue;
                }
                compare(&r, fault, keys)
            }
        }
        for seq in [b"\xff".as_slice(), b"\x03", b"q", b"rwwI?mrlq"] {
            compare(&request(root, host, 0), 0, seq)
        }
    }
    println!("{count}")
}

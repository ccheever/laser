use exact_apple_tool::interactive::{HumanSimulator, Selection};
use std::{
    cell::RefCell,
    collections::BTreeSet,
    path::{Path, PathBuf},
    time::Duration,
};
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
const DEV_SESSION: &str = "dev-interactive";
const DEFAULT_IOS_URL: &str = "exact3:///";
struct SystemTime;
const UNIX_EPOCH: () = ();
impl SystemTime {
    fn now() -> Self {
        Self
    }
    fn duration_since(&self, _: ()) -> Result<Duration, ()> {
        Ok(Duration::from_millis(123))
    }
}
#[derive(Default)]
struct Job {
    trace: Vec<String>,
    fault: u32,
    next: u32,
}
thread_local! {static JOB:RefCell<Job>=RefCell::default();}
fn with<T>(f: impl FnOnce(&mut Job) -> T) -> T {
    JOB.with(|j| f(&mut j.borrow_mut()))
}
fn record(s: impl Into<String>) {
    with(|j| j.trace.push(s.into()))
}
fn is(x: u32) -> bool {
    with(|j| j.fault == x)
}
fn fault(x: u32) -> Result<(), String> {
    if is(x) {
        Err(format!("fault {x}"))
    } else {
        Ok(())
    }
}
fn next() -> u32 {
    with(|j| {
        j.next += 1;
        j.next
    })
}
macro_rules! eprintln{($($a:tt)*)=>{record(format!($($a)*))}}
#[derive(Debug)]
struct Publication(u32);
impl Drop for Publication {
    fn drop(&mut self) {
        record(format!("release {}", self.0))
    }
}
struct Resident;
impl Resident {
    fn preflight(session: &str, app: &Path) -> Result<Option<()>, String> {
        record(format!("preflight {session} {}", app.display()));
        fault(1)?;
        Ok(is(2).then_some(()))
    }
    fn launch_with(
        session: &str,
        out: &Path,
        app: &Path,
        f: impl FnOnce(()) -> Result<(), String>,
    ) -> Result<Publication, String> {
        record(format!(
            "stamp {session} {} {}",
            out.display(),
            app.display()
        ));
        fault(7)?;
        f(())?;
        Ok(Publication(next()))
    }
}
struct TerminalGuard;
fn pick_simulator_interactive(
    list: &[HumanSimulator],
    _: Option<&str>,
    _: &mut Option<TerminalGuard>,
) -> Result<Option<HumanSimulator>, String> {
    record("pick");
    fault(4)?;
    Ok(if is(5) { None } else { list.first().cloned() })
}
fn installed_for_app(_: &Path, _: &[HumanSimulator]) -> BTreeSet<String> {
    record("installed");
    BTreeSet::new()
}
fn format_ambiguous(_: &[HumanSimulator]) -> String {
    unreachable!()
}
mod interactive {
    use super::*;
    pub use exact_apple_tool::interactive::{select_simulator, sort_candidates};
    pub fn list_available() -> Result<Vec<HumanSimulator>, String> {
        record("list");
        fault(3)?;
        Ok(vec![HumanSimulator {
            udid: if is(16) { "B" } else { "A" }.into(),
            name: "iPhone".into(),
            runtime: "com.apple.CoreSimulator.SimRuntime.iOS-19-0".into(),
            state: "Booted".into(),
            device_type: "".into(),
        }])
    }
    pub fn read_remembered(_: &Path) -> Option<String> {
        record("read");
        None
    }
    pub fn write_remembered(_: &Path, id: &str) -> Result<(), String> {
        record(format!("remember {id}"));
        fault(17)
    }
    pub fn boot_and_raise(sim: &HumanSimulator) -> Result<(), String> {
        record(format!("boot {}", sim.udid));
        fault(8)
    }
    pub fn launch_interactive(
        sim: &HumanSimulator,
        p: &Publication,
        url: &str,
    ) -> Result<Option<u32>, String> {
        record(format!("launch {} {} {url}", sim.udid, p.0));
        fault(9)?;
        Ok(if is(10) { None } else { Some(next()) })
    }
    pub fn spawn_log_stream(id: &str, pid: Option<u32>) -> Result<Child, String> {
        record(format!("log {id} {pid:?}"));
        fault(11)?;
        Ok(Child(next()))
    }
}
fn prune_stale_ios_runs(p: &Path) {
    record(format!("clean {}", p.display()))
}
mod server {
    pub fn run_name() -> String {
        format!("{}-123", std::process::id())
    }
    pub fn prune_stale_runs(p: &super::Path) {
        super::prune_stale_ios_runs(p)
    }
}
mod fs {
    use super::*;
    pub fn create_dir_all(p: &Path) -> Result<(), String> {
        record(format!("create {}", p.display()));
        fault(6)
    }
    pub fn remove_dir_all(p: impl AsRef<Path>) -> Result<(), String> {
        record(format!("remove {}", p.as_ref().display()));
        fault(15)
    }
}
struct Child(u32);
impl Child {
    fn id(&self) -> u32 {
        self.0
    }
    fn kill(&mut self) -> Result<(), String> {
        record(format!("kill {}", self.0));
        fault(14)
    }
    fn wait(&mut self) -> Result<(), String> {
        record(format!("wait {}", self.0));
        fault(14)
    }
}
struct Stdio(bool);
impl Stdio {
    fn null() -> Self {
        Self(false)
    }
    fn inherit() -> Self {
        Self(true)
    }
}
struct Command;
impl Command {
    fn new(x: &Path) -> Self {
        record(format!("spawn {}", x.display()));
        Self
    }
    fn stdout(self, s: Stdio) -> Self {
        assert!(!s.0);
        self
    }
    fn stderr(self, s: Stdio) -> Self {
        assert!(s.0);
        self
    }
    fn spawn(self) -> Result<Child, String> {
        fault(13)?;
        Ok(Child(next()))
    }
}
struct InputWatch;
enum SourceTarget {
    Macos,
}
impl InputWatch {
    fn observe(&mut self, _: SourceTarget, paths: Vec<PathBuf>, ok: bool) {
        record(format!("observe {paths:?} {ok}"))
    }
}
mod exact_macos {
    pub mod build {
        use super::super::*;
        pub struct Product {
            pub executable: PathBuf,
            pub bundle: PathBuf,
        }
        pub fn build_dev_generation_observing(
            app: &Path,
            cache: &Path,
            n: Option<u64>,
            paths: Option<&mut Vec<PathBuf>>,
        ) -> Result<Product, String> {
            let gen = n.unwrap();
            record(format!("build {} {} {gen}", app.display(), cache.display()));
            paths.unwrap().push(app.join("a"));
            fault(12)?;
            let bundle = if is(18) {
                cache.join("ExactDevHost.app.gen-shared")
            } else {
                cache.join(format!("app-gen-{gen}/App"))
            };
            Ok(Product {
                executable: bundle.join("program"),
                bundle,
            })
        }
    }
}
mod old {
    use super::*;
    include!("old_runner.rs");
    include!("exercise.rs");
}
mod new {
    use super::*;
    include!("new_runner.rs");
    include!("exercise.rs");
}

fn main() {
    let plan = [(0, 0), (2, 0), (1, 0), (2, 0), (4, 0), (5, 0), (6, 0)];
    if let Some(arm) = std::env::args().nth(1) {
        let start = std::time::Instant::now();
        let mut sum = 0;
        for _ in 0..1000 {
            sum += std::hint::black_box(if arm == "k" {
                new::run(&plan)
            } else {
                old::run(&plan)
            })
            .len();
        }
        println!("{} {sum}", start.elapsed().as_nanos());
        return;
    }
    let mut count = 0;
    for task in 0..8 {
        for f in 0..=18 {
            for prefix in [
                vec![],
                vec![(0, 0), (2, 0), (4, 0)],
                vec![(4, 18), (2, 0), (0, 10)],
                vec![(0, 7), (4, 13)],
            ] {
                let mut steps = prefix;
                steps.push((task, f));
                steps.extend([(1, 0), (5, 0), (2, 0), (3, 0), (6, 0)]);
                let a = old::run(&steps);
                let b = new::run(&steps);
                assert_eq!(a, b, "{steps:?}");
                count += 1
            }
        }
    }
    for name in [
        "cache/app-gen-2/A",
        "cache/app-gen-/x",
        "cache/myapp-gen-2/A",
        "cache/ExactDevHost.app.gen-7",
        "cache/ExactDevHost.app.gen",
        "other/app-gen-2/A",
        "cache/dir/app-gen-2/x",
        "cache",
        "/",
        "",
    ] {
        assert_eq!(old::cleanup(name), new::cleanup(name), "{name}");
        count += 1
    }
    assert_eq!(count, 618);
    println!("{count}")
}

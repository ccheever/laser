//! Blind-review regressions. Subprocess tests use private scratch directories,
//! explicit readiness files, and safety deadlines; none requires a GPU.
use crate::tune_tests::{ADD, Fake, run, scratch, space};
use crate::{tune::*, tune_io as io, tune_lock::TimingLock, tune_process as process, *};
use laser_core::Json;
use std::{
    fs,
    path::Path,
    process::Command,
    time::{Duration, Instant},
};
unsafe extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
}

fn read(path: &Path) -> Json {
    Json::parse(&fs::read_to_string(path).unwrap()).unwrap()
}
fn refuse(path: &Path, value: &Json) {
    let mut fake = Fake::default();
    assert!(replay_with(value, &mut fake, false).is_err());
    assert!(fake.calls.is_empty());
    fs::write(path, value.to_string_compact()).unwrap();
    assert!(load_checked(path).is_err());
}
fn journal(value: &Json) -> Vec<Json> {
    fs::read_to_string(io::string(value, "journal").unwrap())
        .unwrap()
        .lines()
        .map(|l| Json::parse(l).unwrap())
        .collect()
}
fn rewrite_journal(value: &mut Json, rows: &[Json]) {
    let text = rows
        .iter()
        .map(|r| r.to_string_compact() + "\n")
        .collect::<String>();
    fs::write(io::string(value, "journal").unwrap(), &text).unwrap();
    value.set("journal_sha256", io::hash(text.as_bytes()));
}
#[test]
fn forged_unstable_winner_swap_is_refused_before_device_or_load() {
    let dir = scratch();
    let path = dir.0.join("schedule.json");
    run(
        &mut Fake {
            drift: true,
            ..Default::default()
        },
        &path,
    );
    let original = read(&path);
    let rows = journal(&original);
    let loser = rows
        .iter()
        .find(|r| {
            r.get("event").and_then(Json::as_str) == Some("checked")
                && r.get("id").and_then(Json::as_i64) == Some(0)
        })
        .unwrap();
    let mut changed = original.clone();
    for key in ["schedule", "evidence"] {
        changed.set(key, loser.get(key).unwrap().clone());
    }
    refuse(&path, &changed);
    changed.set("winner", 0usize);
    refuse(&path, &changed);
    // Even replacing selection and its hash cannot make an unstable row win.
    let mut rows = rows;
    rows.last_mut().unwrap().set("winner", 0usize);
    rewrite_journal(&mut changed, &rows);
    refuse(&path, &changed);
}
#[test]
fn unused_parameter_is_bound_into_evidence() {
    let dir = scratch();
    let path = dir.0.join("schedule.json");
    let source = ADD.replace("params [N, BN]", "params [N, BN, UNUSED]");
    let mut declared = space();
    declared.fixed.insert("UNUSED".into(), "1".into());
    search_with(
        &source,
        Path::new("unused.tile"),
        &declared,
        &SearchOptions::default(),
        &path,
        &mut Fake::default(),
        false,
    )
    .unwrap();
    let mut value = read(&path);
    assert_eq!(
        value.get("schedule"),
        value.get("evidence").unwrap().get("schedule")
    );
    let mut schedule = value.get("schedule").unwrap().clone();
    let mut parameters = schedule.get("parameters").unwrap().clone();
    parameters.set("UNUSED", 2usize);
    schedule.set("parameters", parameters);
    value.set("schedule", schedule);
    refuse(&path, &value);
}
#[test]
fn journal_tampering_is_refused_by_replay_and_load_checked() {
    let dir = scratch();
    let path = dir.0.join("schedule.json");
    run(&mut Fake::default(), &path);
    let value = read(&path);
    assert!(load_checked(&path).is_ok());
    let jp = io::string(&value, "journal").unwrap();
    let mut contents = fs::read_to_string(jp).unwrap();
    contents.push('\n');
    fs::write(jp, contents).unwrap();
    refuse(&path, &value);
}
#[test]
fn incomplete_epochs_and_rejected_winners_are_refused_even_with_updated_hash() {
    for mode in ["samples", "epoch_end", "rejection", "unstable"] {
        let dir = scratch();
        let path = dir.0.join("schedule.json");
        run(&mut Fake::default(), &path);
        let mut value = read(&path);
        let mut rows = journal(&value);
        match mode {
            "samples" | "epoch_end" => {
                let index = rows
                    .iter()
                    .position(|r| r.get("event").and_then(Json::as_str) == Some(mode))
                    .unwrap();
                rows.remove(index);
            }
            _ => {
                let rank = rows
                    .iter_mut()
                    .find(|r| {
                        r.get("event").and_then(Json::as_str) == Some("rank")
                            && r.get("id").and_then(Json::as_i64) == Some(0)
                    })
                    .unwrap();
                if mode == "rejection" {
                    rank.set(mode, "E_AGREEMENT");
                } else {
                    rank.set(mode, true);
                }
            }
        }
        rewrite_journal(&mut value, &rows);
        refuse(&path, &value);
    }
}

struct Expiring {
    fake: Fake,
    start: Instant,
    exhausted: bool,
    fail: bool,
}
impl Device for Expiring {
    fn now(&self) -> Instant {
        self.start + Duration::from_secs(if self.exhausted { 541 } else { 0 })
    }
    fn execute(
        &mut self,
        p: &Program,
        sources: &[String],
        b: &mut Buffers,
        runs: usize,
        timeout: Duration,
    ) -> Result<DeviceBenchmark> {
        let result = self.fake.execute(p, sources, b, runs, timeout);
        // Expire on the last dispatch of the last epoch, after other complete
        // candidates exist. Test both success and a watchdog timeout result.
        if self.fake.timed.len() == 6 {
            self.exhausted = true;
            if self.fail {
                return Err(Diagnostic::new("E_TUNE_TIMEOUT", "epoch deadline"));
            }
        }
        result
    }
}
#[test]
fn final_dispatch_epoch_exhaustion_never_publishes() {
    for fail in [false, true] {
        let dir = scratch();
        let path = dir.0.join("schedule.json");
        let mut device = Expiring {
            fake: Fake::default(),
            start: Instant::now(),
            exhausted: false,
            fail,
        };
        let result = search_with(
            ADD,
            Path::new("add.tile"),
            &space(),
            &SearchOptions::default(),
            &path,
            &mut device,
            false,
        );
        assert_eq!(result.err().unwrap().code, "E_TUNE_TIMEOUT");
        assert_eq!(device.fake.timed.len(), 6);
        assert!(!path.exists());
        let log = fs::read_to_string(path.with_extension("jsonl")).unwrap();
        assert!(!log.contains("\"event\":\"selection\""));
        assert!(!log.contains("\"event\":\"rank\""));
    }
}
#[test]
fn nan_spread_and_out_of_range_intervals_never_rank() {
    assert!(!stable_spread(f64::NAN, 0.15));
    assert!(!stable_spread(f64::INFINITY, 0.15));
    for sample in [f64::NAN, f64::INFINITY, 0.0, 1e-10, 60.01, f64::MAX] {
        let mut result = CandidateResult {
            id: 0,
            values: Default::default(),
            schedule: None,
            rejection: None,
            samples: vec![vec![sample; 25]; 3],
            median_seconds: None,
            epoch_spread: None,
            unstable: false,
        };
        result.rank(&SearchOptions::default());
        assert!(result.unstable);
        assert!(result.rejection.is_some());
        assert_eq!(winner(&[result]), None);
    }
    assert!(valid_samples(&[1e-9, 60.0], 2));
}
#[test]
fn dead_pid_lock_is_reclaimed_but_shell_and_live_pid_locks_are_preserved() {
    let dir = scratch();
    let path = dir.0.join("lock");
    fs::create_dir(&path).unwrap();
    for _ in 0..3 {
        assert!(TimingLock::try_acquire(&path).unwrap().is_none());
    }
    assert!(path.exists());
    assert!(!path.join("pid").exists());
    // Spawn and reap a real PID rather than guessing an unused number.
    let mut child = Command::new("/bin/sh")
        .args(["-c", "exit 0"])
        .spawn()
        .unwrap();
    let dead = child.id();
    child.wait().unwrap();
    assert!(!process::pid_alive(dead as i32).unwrap());
    fs::write(path.join("pid"), format!("{dead} 123\n")).unwrap();
    assert!(TimingLock::try_acquire(&path).unwrap().is_none());
    let lock = TimingLock::try_acquire(&path).unwrap().unwrap();
    let owner = fs::read_to_string(path.join("pid")).unwrap();
    assert_eq!(
        owner.split_whitespace().next().unwrap(),
        std::process::id().to_string()
    );
    assert_eq!(owner.split_whitespace().count(), 2);
    assert!(TimingLock::try_acquire(&path).unwrap().is_none());
    assert_eq!(fs::read_to_string(path.join("pid")).unwrap(), owner);
    lock.release().unwrap();
    assert!(!path.exists());
}

fn wait_until(mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !ready() {
        assert!(
            Instant::now() < deadline,
            "readiness/cleanup deadline expired"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}
fn pid(path: &Path) -> i32 {
    fs::read_to_string(path).unwrap().trim().parse().unwrap()
}
fn assert_gone(path: &Path) {
    let id = pid(path);
    wait_until(|| !process::pid_alive(id).unwrap());
}
const CHILD_SCRIPT: &str = "echo $$ > \"$TUNE_TEST_DIR/child.pid\"; /bin/sleep 60 & echo $! > \"$TUNE_TEST_DIR/descendant.pid\"; wait";

struct LockChecking {
    fake: Fake,
    path: std::path::PathBuf,
    launches: usize,
}
impl Device for LockChecking {
    fn execute(
        &mut self,
        p: &Program,
        sources: &[String],
        buffers: &mut Buffers,
        runs: usize,
        timeout: Duration,
    ) -> Result<DeviceBenchmark> {
        let owner = fs::read_to_string(self.path.join("pid")).unwrap();
        assert_eq!(
            owner.split_whitespace().next().unwrap(),
            std::process::id().to_string()
        );
        assert!(TimingLock::try_acquire(&self.path).unwrap().is_none());
        self.launches += 1;
        self.fake.execute(p, sources, buffers, runs, timeout)
    }
}

#[test]
fn subprocess_worker() {
    let Ok(mode) = std::env::var("TUNE_TEST_WORKER") else {
        return;
    };
    let dir = std::path::PathBuf::from(std::env::var_os("TUNE_TEST_DIR").unwrap());
    let _signals = process::Signals::install().unwrap();
    if mode == "lock-coverage" {
        let path = dir.join("projects/laser-lanes/.gpu-timing.lock");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut device = LockChecking {
            fake: Fake::default(),
            path: path.clone(),
            launches: 0,
        };
        let output = dir.join("schedule.json");
        search_with(
            ADD,
            Path::new("add.tile"),
            &space(),
            &SearchOptions::default(),
            &output,
            &mut device,
            true,
        )
        .unwrap();
        assert!(!path.exists());
        replay_with(&read(&output), &mut device, true).unwrap();
        assert!(!path.exists());
        assert_eq!(device.launches, 9); // Two admissions, six timed, one replay.
        return;
    }
    if mode == "compiler" {
        let result = crate::tune_device::build(process::Deadline::after(
            Instant::now(),
            Duration::from_secs(1),
        ));
        assert_eq!(result.unwrap_err().code, "E_TUNE_TIMEOUT");
    } else {
        let lock = TimingLock::acquire_at(&dir.join("lock")).unwrap();
        let result = process::bounded_output(
            Command::new("/bin/sh").args(["-c", CHILD_SCRIPT]),
            &dir,
            process::Deadline::after(Instant::now(), Duration::from_secs(20)),
        );
        assert_eq!(result.unwrap_err().code, "E_TUNE_INTERRUPTED");
        lock.release().unwrap();
    }
    assert_gone(&dir.join("child.pid"));
    assert_gone(&dir.join("descendant.pid"));
}
fn worker(dir: &Path, mode: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "--exact",
            "tune_review_tests::subprocess_worker",
            "--nocapture",
        ])
        .env("TUNE_TEST_WORKER", mode)
        .env("TUNE_TEST_DIR", dir);
    command
}
#[test]
fn sigint_and_sigterm_reap_group_before_releasing_lock() {
    for signal in [2, 15] {
        let dir = scratch();
        fs::create_dir(dir.0.join("parent-output")).unwrap();
        let mut command = worker(&dir.0, "signal");
        // The parent watchdog protects the test even if signal cleanup regresses.
        let root = dir.0.clone();
        std::thread::scope(|scope| {
            let task = scope.spawn(move || {
                process::bounded_output(
                    &mut command,
                    &root.join("parent-output"),
                    process::Deadline::after(Instant::now(), Duration::from_secs(15)),
                )
            });
            // Separate output files for the worker's own watchdog.
            wait_until(|| dir.0.join("descendant.pid").exists() && dir.0.join("lock/pid").exists());
            let holder = fs::read_to_string(dir.0.join("lock/pid")).unwrap();
            let holder: i32 = holder.split_whitespace().next().unwrap().parse().unwrap();
            assert_eq!(unsafe { kill(holder, signal) }, 0);
            let output = task.join().unwrap().unwrap();
            assert!(
                output.status.success(),
                "{} {}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
        });
        assert!(!dir.0.join("lock").exists());
        assert_gone(&dir.0.join("child.pid"));
        assert_gone(&dir.0.join("descendant.pid"));
    }
}
#[test]
fn hung_driver_compiler_and_its_descendant_are_killed() {
    use std::os::unix::fs::PermissionsExt;
    if !cfg!(target_os = "macos") {
        return;
    }
    let dir = scratch();
    let compiler = dir.0.join("xcrun");
    fs::write(&compiler, format!("#!/bin/sh\n{CHILD_SCRIPT}\n")).unwrap();
    fs::set_permissions(&compiler, fs::Permissions::from_mode(0o755)).unwrap();
    let mut command = worker(&dir.0, "compiler");
    command
        .env("PATH", &dir.0)
        .env("CARGO_TARGET_DIR", dir.0.join("target"));
    let parent_output = dir.0.join("parent-output");
    fs::create_dir(&parent_output).unwrap();
    let output = process::bounded_output(
        &mut command,
        &parent_output,
        process::Deadline::after(Instant::now(), Duration::from_secs(15)),
    )
    .unwrap();
    assert!(
        output.status.success(),
        "{} {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_gone(&dir.0.join("child.pid"));
    assert_gone(&dir.0.join("descendant.pid"));
}
#[test]
fn dropping_child_handle_kills_and_reaps_it() {
    let mut command = Command::new("/bin/sleep");
    command.arg("60");
    let child = process::OwnedChild::spawn(&mut command).unwrap();
    let pid = child.id() as i32;
    assert!(process::pid_alive(pid).unwrap());
    drop(child);
    assert!(!process::pid_alive(pid).unwrap());
}

#[test]
fn admission_epochs_and_replay_hold_the_same_lock_without_nesting() {
    let dir = scratch();
    let output = dir.0.join("parent-output");
    fs::create_dir(&output).unwrap();
    let mut command = worker(&dir.0, "lock-coverage");
    command.env("HOME", &dir.0);
    let result = process::bounded_output(
        &mut command,
        &output,
        process::Deadline::after(Instant::now(), Duration::from_secs(15)),
    )
    .unwrap();
    assert!(
        result.status.success(),
        "{} {}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

//! One watchdog for compiler, snapshots, and device children. Signals only set
//! a flag; ordinary Rust control flow reaps children before releasing GPU locks.
use crate::tune_io::io_error;
use crate::{Diagnostic, Result};
use std::{
    fs::{self, File},
    os::unix::process::CommandExt,
    path::Path,
    process::{Child, Command, Output, Stdio},
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicI32, Ordering},
    },
    time::{Duration, Instant},
};

unsafe extern "C" {
    fn signal(number: i32, handler: usize) -> usize;
    fn kill(pid: i32, signal: i32) -> i32;
}
const SIGINT: i32 = 2;
const SIGTERM: i32 = 15;
const SIGKILL: i32 = 9;
// POSIX signal delivery is process-wide. This is the only mutable signal state;
// the handler performs no allocation, I/O, locking, or child/lock destruction.
static INTERRUPTED: AtomicI32 = AtomicI32::new(0);
static SIGNAL_SCOPE: Mutex<()> = Mutex::new(());
extern "C" fn interrupted(number: i32) {
    INTERRUPTED.store(number, Ordering::Relaxed);
}

pub(crate) struct Signals {
    previous: [usize; 2],
    _scope: MutexGuard<'static, ()>,
}
impl Signals {
    pub fn install() -> Result<Self> {
        let scope = SIGNAL_SCOPE.lock().map_err(io_error)?;
        INTERRUPTED.store(0, Ordering::Relaxed);
        let mut previous = [0; 2];
        for (i, number) in [SIGINT, SIGTERM].into_iter().enumerate() {
            // SAFETY: the static C handler has the POSIX signal ABI and only
            // uses a lock-free atomic. Previous handlers are restored on exit.
            previous[i] = unsafe { signal(number, interrupted as *const () as usize) };
            if previous[i] == usize::MAX {
                if i == 1 {
                    unsafe {
                        signal(SIGINT, previous[0]);
                    }
                }
                return Err(io_error(std::io::Error::last_os_error()));
            }
        }
        Ok(Self {
            previous,
            _scope: scope,
        })
    }
}
impl Drop for Signals {
    fn drop(&mut self) {
        for (number, previous) in [SIGINT, SIGTERM].into_iter().zip(self.previous) {
            if unsafe { signal(number, previous) } == usize::MAX {
                fatal("could not restore signal handler");
            }
        }
        INTERRUPTED.store(0, Ordering::Relaxed);
    }
}
pub(crate) fn check_signal() -> Result<()> {
    let number = INTERRUPTED.load(Ordering::Relaxed);
    if number == 0 {
        Ok(())
    } else {
        Err(Diagnostic::new(
            "E_TUNE_INTERRUPTED",
            format!("received signal {number}"),
        ))
    }
}
pub(crate) fn fatal(message: impl std::fmt::Display) -> ! {
    eprintln!("tile tune: fatal cleanup failure: {message}");
    std::process::abort()
}

pub(crate) fn pid_alive(pid: i32) -> Result<bool> {
    if pid <= 0 {
        return Err(io_error("invalid lock holder PID"));
    }
    // A reused PID remains alive: conservatively wait rather than take over.
    if unsafe { kill(pid, 0) } == 0 {
        return Ok(true);
    }
    match std::io::Error::last_os_error().raw_os_error() {
        Some(3) => Ok(false), // ESRCH, on Darwin and Linux
        Some(1) => Ok(true),  // EPERM still proves that the process exists
        _ => Err(io_error(std::io::Error::last_os_error())),
    }
}

pub(crate) struct OwnedChild {
    child: Child,
    reaped: bool,
}
impl OwnedChild {
    pub fn spawn(command: &mut Command) -> Result<Self> {
        check_signal()?;
        // std calls setpgid(0, 0) before exec: compiler descendants and drivers
        // belong to our child's group, never the caller's shell group.
        command.process_group(0);
        let child = command.spawn().map_err(io_error)?;
        Ok(Self {
            child,
            reaped: false,
        })
    }
    #[cfg(test)]
    pub fn id(&self) -> u32 {
        self.child.id()
    }
    fn terminate(&mut self) -> Result<()> {
        if self.reaped {
            return Ok(());
        }
        if unsafe { kill(-(self.child.id() as i32), SIGKILL) } != 0
            && std::io::Error::last_os_error().raw_os_error() != Some(3)
        {
            return Err(io_error(std::io::Error::last_os_error()));
        }
        self.child.wait().map_err(io_error)?;
        self.reaped = true;
        Ok(())
    }
}
impl Drop for OwnedChild {
    fn drop(&mut self) {
        if let Err(e) = self.terminate() {
            fatal(e);
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Deadline(Instant);
impl Deadline {
    pub fn after(start: Instant, budget: Duration) -> Self {
        Self(start + budget)
    }
    pub fn remaining_at(self, now: Instant) -> Result<Duration> {
        check_signal()?;
        self.0
            .checked_duration_since(now)
            .filter(|d| !d.is_zero())
            .ok_or_else(|| Diagnostic::new("E_TUNE_TIMEOUT", "absolute time budget exhausted"))
    }
    pub fn remaining(self) -> Result<Duration> {
        self.remaining_at(Instant::now())
    }
}

pub(crate) fn bounded_output(
    command: &mut Command,
    scratch: &Path,
    deadline: Deadline,
) -> Result<Output> {
    deadline.remaining()?;
    // Files avoid pipe backpressure deadlocking either the child or watchdog.
    let stdout = scratch.join("stdout");
    let stderr = scratch.join("stderr");
    command.stdout(Stdio::from(File::create(&stdout).map_err(io_error)?));
    command.stderr(Stdio::from(File::create(&stderr).map_err(io_error)?));
    let mut child = OwnedChild::spawn(command)?;
    let status = loop {
        deadline.remaining()?;
        if let Some(status) = child.child.try_wait().map_err(io_error)? {
            break status;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    // Also terminate descendants when their leader exited first.
    child.terminate()?;
    deadline.remaining()?;
    Ok(Output {
        status,
        stdout: fs::read(stdout).map_err(io_error)?,
        stderr: fs::read(stderr).map_err(io_error)?,
    })
}

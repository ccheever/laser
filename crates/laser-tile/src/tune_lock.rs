//! The shared mkdir/rmdir protocol also admits shell holders without PID files.
use crate::{
    Result,
    tune_io::io_error,
    tune_process::{self, Deadline},
};
use std::{
    fs::{self, File},
    io::Read,
    os::fd::{AsRawFd, FromRawFd},
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
unsafe extern "C" {
    fn unlinkat(fd: i32, path: *const std::ffi::c_char, flags: i32) -> i32;
    fn openat(fd: i32, path: *const std::ffi::c_char, flags: i32, ...) -> i32;
}

pub(crate) struct TimingLock {
    pub path: PathBuf,
    start: Instant,
    owner: String,
    released: bool,
}
impl TimingLock {
    pub fn acquire() -> Result<Self> {
        let home = std::env::var_os("HOME")
            .ok_or_else(|| io_error("HOME is required for the shared timing lock"))?;
        Self::acquire_at(&PathBuf::from(home).join("projects/laser-lanes/.gpu-timing.lock"))
    }
    pub(crate) fn acquire_at(path: &Path) -> Result<Self> {
        loop {
            tune_process::check_signal()?;
            if let Some(lock) = Self::try_acquire(path)? {
                return Ok(lock);
            }
            eprintln!("tile tune: waiting for shared GPU timing lock (retry in 15s)");
            let retry = Instant::now() + Duration::from_secs(15);
            while Instant::now() < retry {
                tune_process::check_signal()?;
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }
    pub(crate) fn try_acquire(path: &Path) -> Result<Option<Self>> {
        match fs::create_dir(path) {
            Ok(()) => {
                let owner = format!(
                    "{} {}\n",
                    std::process::id(),
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map_err(io_error)?
                        .as_nanos()
                );
                if let Err(e) = fs::write(path.join("pid"), &owner) {
                    if let Err(cleanup) = fs::remove_dir(path) {
                        tune_process::fatal(cleanup);
                    }
                    return Err(io_error(e));
                }
                Ok(Some(Self {
                    path: path.into(),
                    start: Instant::now(),
                    owner,
                    released: false,
                }))
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                Self::reclaim_dead(path)?;
                Ok(None)
            }
            Err(e) => Err(io_error(e)),
        }
    }
    fn reclaim_dead(path: &Path) -> Result<()> {
        // Keep the original directory open. unlinkat makes simultaneous stale
        // reclaimers race on that inode, never on a replacement holder's pid.
        let directory = match File::open(path) {
            Ok(d) => d,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(io_error(e)),
        };
        // Read via the opened directory as well, so a delayed contender cannot
        // mistake a replacement directory's owner for the one it opened.
        let fd = unsafe { openat(directory.as_raw_fd(), c"pid".as_ptr(), 0) }; // O_RDONLY
        if fd < 0 {
            let e = std::io::Error::last_os_error();
            return if e.kind() == std::io::ErrorKind::NotFound {
                Ok(())
            } else {
                Err(io_error(e))
            };
        }
        // SAFETY: openat returned a new descriptor, owned only by this File.
        let mut file = unsafe { File::from_raw_fd(fd) };
        let mut owner = String::new();
        file.read_to_string(&mut owner).map_err(io_error)?;
        let mut fields = owner.split_whitespace();
        let pid = fields.next().and_then(|p| p.parse::<i32>().ok());
        let stamp = fields.next().and_then(|p| p.parse::<u128>().ok());
        let (Some(pid), Some(_)) = (pid, stamp) else {
            return Ok(());
        };
        if fields.next().is_some() || tune_process::pid_alive(pid)? {
            return Ok(());
        }
        if unsafe { unlinkat(directory.as_raw_fd(), c"pid".as_ptr(), 0) } != 0 {
            let e = std::io::Error::last_os_error();
            if e.kind() == std::io::ErrorKind::NotFound {
                return Ok(());
            }
            return Err(io_error(e));
        }
        // Only the successful pid unlinker removes this directory. Until then
        // everyone else sees a shell-style lock and waits.
        fs::remove_dir(path).map_err(io_error)
    }
    pub fn remaining(&self) -> Result<Duration> {
        Deadline::after(self.start, Duration::from_secs(540)).remaining()
    }
    pub fn elapsed(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }
    pub fn release(mut self) -> Result<()> {
        self.release_inner()
    }
    fn release_inner(&mut self) -> Result<()> {
        if self.released {
            return Ok(());
        }
        if fs::read_to_string(self.path.join("pid")).map_err(io_error)? != self.owner {
            return Err(io_error("GPU lock ownership changed before release"));
        }
        fs::remove_file(self.path.join("pid")).map_err(io_error)?;
        fs::remove_dir(&self.path).map_err(io_error)?;
        self.released = true;
        Ok(())
    }
}
impl Drop for TimingLock {
    fn drop(&mut self) {
        if let Err(e) = self.release_inner() {
            tune_process::fatal(e);
        }
    }
}

// Deterministic OS completions shared by the two independently compiled
// origin implementations. Keep the observed request order, including Drop.
use super::{refusal, Result};
use rustix::{
    fs::{AtFlags, Mode, OFlags},
    io::Errno,
};
use std::{
    cell::RefCell,
    io::{self, Write},
    path::Path,
};
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Run {
    cut: u32,
    pub calls: Vec<(u32, u32, u64)>,
    pub bytes: Vec<u8>,
    pub published: bool,
}
thread_local! {static RUN:RefCell<Run>=RefCell::new(Run::default());}
pub fn reset(cut: u32) {
    RUN.with(|r| {
        *r.borrow_mut() = Run {
            cut,
            ..Run::default()
        }
    })
}
pub fn snapshot() -> Run {
    RUN.with(|r| r.borrow().clone())
}
fn cut() -> u32 {
    RUN.with(|r| r.borrow().cut)
}
fn complete(op: u32, e: u32, v: u64) {
    RUN.with(|r| r.borrow_mut().calls.push((op, e, v)))
}
pub struct File(pub u8);
impl Drop for File {
    fn drop(&mut self) {
        if self.0 == 3 {
            complete(5, 0, 0)
        }
    }
}
impl Write for File {
    fn flush(&mut self) -> io::Result<()> {
        panic!("unexpected flush")
    }
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        assert_eq!(self.0, 3);
        let count = RUN.with(|r| r.borrow().calls.iter().filter(|e| e.0 == 3).count());
        let n = match cut() {
            3 | 14 => {
                complete(3, 1, 0);
                return Err(io::Error::other("write"));
            }
            10 => b.len().min(2),
            11 if count < 2 => {
                complete(3, 5, 0);
                return Err(io::ErrorKind::Interrupted.into());
            }
            12 => 0,
            13 if count < 3 => 1,
            13 => {
                complete(3, 1, 0);
                return Err(io::Error::other("late write"));
            }
            _ => b.len(),
        };
        complete(3, 0, n as u64);
        RUN.with(|r| r.borrow_mut().bytes.extend_from_slice(&b[..n]));
        Ok(n)
    }
}
impl File {
    pub fn sync_all(&self) -> io::Result<()> {
        let bad = cut() == 4;
        complete(4, bad as u32, 0);
        if bad {
            Err(io::Error::other("sync"))
        } else {
            Ok(())
        }
    }
}
pub struct SystemRandom;
impl SystemRandom {
    pub fn new() -> Self {
        Self
    }
    pub fn fill(&self, id: &mut [u8]) -> std::result::Result<(), ()> {
        assert_eq!(id.len(), 16);
        id.fill(171);
        let bad = cut() == 1;
        complete(1, bad as u32, 0);
        if bad {
            Err(())
        } else {
            Ok(())
        }
    }
}
fn name(s: &str) {
    assert_eq!(s, ".publish-abababababababababababababababab")
}
pub fn openat(root: &File, s: &str, flags: OFlags, mode: Mode) -> rustix::io::Result<File> {
    name(s);
    assert_eq!(root.0, 1);
    assert_eq!(
        flags,
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC
    );
    assert_eq!(mode.bits(), 0o644);
    let bad = cut() == 2;
    complete(2, bad as u32, 0);
    if bad {
        Err(Errno::EXIST)
    } else {
        Ok(File(3))
    }
}
pub fn unlinkat(root: &File, s: &str, flags: AtFlags) -> rustix::io::Result<()> {
    name(s);
    assert_eq!(root.0, 1);
    assert_eq!(flags, AtFlags::empty());
    let bad = matches!(cut(), 9 | 14) || RUN.with(|r| r.borrow().published);
    complete(9, bad as u32, 0);
    if bad {
        Err(Errno::NOENT)
    } else {
        Ok(())
    }
}
pub fn renameat(root: &File, s: &str, dest: &File, path: &Path) -> rustix::io::Result<()> {
    name(s);
    assert_eq!(root.0, 1);
    assert_eq!(path, Path::new("head.json"));
    let op = if dest.0 == 2 { 6 } else { 7 };
    let (event, result) = match cut() {
        6 => (1, Err(Errno::IO)),
        7 => (2, Err(Errno::ISDIR)),
        _ => (0, Ok(())),
    };
    complete(op, event, 0);
    RUN.with(|r| r.borrow_mut().published = event == 0);
    result
}
pub fn sync_after_replace(dir: &File, path: &str) -> Result<()> {
    assert_eq!((dir.0, path), (1, "head.json"));
    let bad = cut() == 8;
    complete(8, bad as u32, 0);
    if bad {
        Err(refusal("toolchain.durability-uncertain", "sync head"))
    } else {
        Ok(())
    }
}
pub struct Stat {
    pub st_mode: rustix::fs::RawMode,
    pub st_size: i64,
}
pub fn statat(dir: &File, path: &Path, flags: AtFlags) -> rustix::io::Result<Stat> {
    assert_eq!(dir.0, 1);
    assert_eq!(path, Path::new("head.json"));
    assert_eq!(flags, AtFlags::SYMLINK_NOFOLLOW);
    let m = match cut() {
        1 => {
            complete(10, 3, 0);
            return Err(Errno::NOENT);
        }
        2 => {
            complete(10, 1, 0);
            return Err(Errno::IO);
        }
        3 => 0o040755,
        4 => 0o120777,
        5 => 0o010700,
        _ => 0o100644,
    };
    complete(10, 0, m as u64);
    Ok(Stat {
        st_mode: m,
        st_size: 123456,
    })
}
pub fn mkdirat(dir: &File, path: &Path, mode: Mode) -> rustix::io::Result<()> {
    assert_eq!(dir.0, 1);
    assert_eq!(path, Path::new("commits"));
    assert_eq!(mode.bits(), 0o755);
    match cut() {
        1 | 4 => {
            complete(11, 4, 0);
            Err(Errno::EXIST)
        }
        2 => {
            complete(11, 1, 0);
            Err(Errno::IO)
        }
        _ => {
            complete(11, 0, 0);
            Ok(())
        }
    }
}
pub fn directory(dir: &File, path: &Path) -> Result<File> {
    assert_eq!(dir.0, 1);
    assert_eq!(path, Path::new("commits"));
    let bad = matches!(cut(), 3 | 4);
    complete(12, bad as u32, 0);
    if bad {
        Err(refusal("toolchain.io", "directory"))
    } else {
        Ok(File(2))
    }
}

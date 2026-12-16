// Run the original private module with a recording Unix boundary. Inject
// failures even at fstat, where a real descriptor race is unsuitable.
use std::{cell::RefCell, path::Path};
#[derive(Default)]
struct Scenario {
    fault: u32,
    owner: u32,
    mode: u32,
    events: Vec<[u64; 7]>,
}
thread_local! {static SCENE:RefCell<Scenario>=RefCell::default();}
struct Fd(u64);
impl Drop for Fd {
    fn drop(&mut self) {
        SCENE.with_borrow_mut(|s| s.events.push([5, 0, 0, self.0, 0, 0, 0]));
    }
}
mod fake {
    use super::*;
    pub mod io {
        #[derive(Clone, Copy, PartialEq)]
        pub struct Errno(pub u32);
        impl Errno {
            pub const EXIST: Self = Self(2);
        }
        impl std::fmt::Display for Errno {
            fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(f, "error {}", self.0)
            }
        }
    }
    pub mod process {
        pub struct User;
        pub fn geteuid() -> User {
            User
        }
        impl User {
            pub fn as_raw(&self) -> u32 {
                17
            }
        }
    }
    pub mod fs {
        use super::*;
        use io::Errno;
        pub use rustix::fs::{Mode, OFlags};
        pub struct Stat {
            pub st_uid: u32,
            pub st_mode: rustix::fs::RawMode,
        }
        fn record(
            op: u64,
            flags: OFlags,
            mode: Mode,
            dir: u64,
            v: u64,
            n: u64,
        ) -> Result<(), Errno> {
            let mut bits = 0;
            for (bit, flag) in [
                (1, OFlags::CREATE),
                (2, OFlags::DIRECTORY),
                (4, OFlags::NOFOLLOW),
                (8, OFlags::CLOEXEC),
                (16, OFlags::WRONLY),
                (32, OFlags::TRUNC),
            ] {
                if flags.contains(flag) {
                    bits |= bit;
                }
            }
            SCENE.with_borrow_mut(|s| {
                let status = match (op, s.fault) {
                    (0, 1) | (1, 3) | (2, 4) | (3 | 4, 5) => 1,
                    (0, 2) => 2,
                    _ => 0,
                };
                s.events
                    .push([op, bits, mode.bits() as u64, dir, status, v, n]);
                if status == 0 {
                    Ok(())
                } else {
                    Err(Errno(status as u32))
                }
            })
        }
        pub fn mkdir(p: &Path, m: Mode) -> Result<(), Errno> {
            assert_eq!(p, Path::new("root/saved-caches"));
            // The frozen wire encodes mkdir as the creation effect.
            record(0, OFlags::CREATE, m, 0, 0, 0)
        }
        pub fn open(p: &Path, f: OFlags, m: Mode) -> Result<Fd, Errno> {
            assert_eq!(p, Path::new("root/saved-caches"));
            record(1, f, m, 0, 42, 0)?;
            Ok(Fd(42))
        }
        pub fn fstat(d: &Fd) -> Result<Stat, Errno> {
            let (u, m) = SCENE.with_borrow(|s| (s.owner, s.mode));
            record(2, OFlags::empty(), Mode::empty(), d.0, u as _, m as _)?;
            Ok(Stat {
                st_uid: u,
                st_mode: m as _,
            })
        }
        pub fn openat(d: &Fd, p: &str, f: OFlags, m: Mode) -> Result<Fd, Errno> {
            assert_eq!(p, "café.cache");
            record(
                if f.contains(OFlags::WRONLY) { 4 } else { 3 },
                f,
                m,
                d.0,
                55,
                0,
            )?;
            Ok(Fd(55))
        }
    }
}
mod stock {
    use super::{Fd as OwnedFd, Fd as File, fake as rustix};
    use std::path::Path;
    include!("stock.in");
}
#[test]
fn cache_traces() {
    use std::io::Write;
    let mut log = std::fs::File::create(env!("CACHE_LOG")).unwrap();
    let parent = Fd(31);
    for kind in 0..4 {
        for fault in 0..6 {
            for (owner, mode) in [(17, 0o700), (17, 0o701), (12, 0o777), (12, 0o700)] {
                SCENE.set(Scenario {
                    fault,
                    owner,
                    mode,
                    events: vec![],
                });
                let (name, answer) = if kind < 2 {
                    (
                        "root/saved-caches",
                        stock::directory(Path::new("root"), kind == 0),
                    )
                } else {
                    ("café.cache", stock::saved(&parent, "café.cache", kind == 3))
                };
                let (fd, msg) = match &answer {
                    Ok(f) => (f.0, ""),
                    Err(e) => (0, e.as_str()),
                };
                SCENE.with_borrow(|s| {
                    writeln!(log, "[{kind},{name:?},{fd},{msg:?},{:?}]", s.events).unwrap()
                });
            }
        }
    }
}

#[test]
fn cache_path_errors() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let root = fixtures("path-errors");
    let parent = reference::directory(&root, true).unwrap();
    let long = "é".repeat(65536);
    for name in ["", "a\0b\u{1}é", &long] {
        for write in [false, true] {
            let stock = reference::saved(&parent, name, write).unwrap_err();
            let actual = private::saved(&parent, name, write).unwrap_err();
            assert_eq!(actual, stock);
        }
    }
    let within = root.join(OsStr::from_bytes(b"bad\xff\x01\n"));
    for create in [false, true] {
        let stock = reference::directory(&within, create).unwrap_err();
        let actual = private::directory(&within, create).unwrap_err();
        assert_eq!(actual, stock);
    }
    std::fs::remove_dir_all(root).unwrap();
}

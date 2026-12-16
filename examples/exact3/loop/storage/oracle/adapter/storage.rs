use super::storage_ffi::ffi::*;
use crate::process::capture;
use rustix::{
    fd::{AsFd, BorrowedFd, OwnedFd},
    fs::{self, AtFlags, Dir, FileType, Mode, OFlags, CWD},
    io::{Errno, Result},
};
use std::collections::HashSet;
use std::ffi::{CStr, CString, OsStr};
use std::fs::{File, TryLockError};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

const OPEN_DIR: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

fn directory(parent: BorrowedFd<'_>, name: impl rustix::path::Arg) -> Result<OwnedFd> {
    fs::openat(parent, name, OPEN_DIR, Mode::empty())
}
fn descent(parent: BorrowedFd<'_>, name: impl rustix::path::Arg) -> Result<OwnedFd> {
    #[cfg(target_os = "linux")]
    let child = fs::openat2(
        parent,
        name,
        OPEN_DIR,
        Mode::empty(),
        fs::ResolveFlags::NO_XDEV,
    )?;
    #[cfg(not(target_os = "linux"))]
    let child = directory(parent, name)?;
    if !lo_storage_same_volume(
        fs::fstat(parent)?.st_dev as u64,
        fs::fstat(&child)?.st_dev as u64,
    )
    .unwrap()
    {
        return Err(Errno::XDEV);
    }
    Ok(child)
}
type Descend = fn(BorrowedFd<'_>, &CStr) -> Result<OwnedFd>;
fn normal(parent: BorrowedFd<'_>, name: &CStr) -> Result<OwnedFd> {
    descent(parent, name)
}

#[derive(Default)]
pub(super) struct Pruned {
    directories: usize,
    left: Vec<Box<CStr>>,
    pub(super) partial: Vec<PathBuf>,
    work: [usize; 3],
}
#[derive(Default)]
struct Driver {
    fds: Vec<OwnedFd>,
    lock: Option<File>,
    report: Pruned,
    error: String,
    errno: Option<Errno>,
    path: PathBuf,
    state: Vec<u64>,
    scan: Vec<Box<CStr>>,
}

fn code(e: Errno) -> u64 {
    match e {
        Errno::NOENT => 1,
        Errno::NOTDIR => 2,
        Errno::LOOP => 3,
        Errno::XDEV => 4,
        Errno::BUSY => 5,
        _ => 6,
    }
}
fn field(b: &[u8], at: u64, n: u64) -> &[u8] {
    &b[at as usize..(at + n) as usize]
}
fn os(b: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(b))
}

impl Driver {
    fn run(
        &mut self,
        job: u32,
        root: &Path,
        input: &[u8],
        descend: Descend,
        protected: &[(&str, &Path)],
    ) -> std::result::Result<(), String> {
        let mut s = vec![0; 64];
        let mut b = Vec::new();
        let mut pending = Vec::new();
        let mut reply = vec![];
        let mut action = 0;
        loop {
            let op = lo_storage_step(action, job, input, &mut s, &mut b, &reply).unwrap();
            if op == 0 {
                break;
            }
            action = 1;
            let flag = s[4];
            let slot = s[2] as usize;
            let mut r = vec![s[1], 0, 0, s[2], s[3], 0];
            let name = if flag == 60 {
                field(input, s[7], s[8])
            } else {
                field(&b, s[7], s[8])
            };
            let effect: Result<()> = (|| {
                match flag {
                    10 => {
                        let deadline = std::time::Instant::now() + super::deadlines::HELPER_LIMIT;
                        match capture(
                            root,
                            &["git", "rev-parse", "--show-toplevel", "--absolute-git-dir"],
                            &[],
                            Some(deadline),
                        ) {
                            Ok(answer) => pending = answer.into_bytes(),
                            Err(e) => {
                                self.error = e;
                                r[2] = 6;
                            }
                        }
                    }
                    11 => {
                        self.path = os(name).join("exact-hourly.lock");
                        self.lock = Some(
                            fs::open(
                                &self.path,
                                OFlags::WRONLY
                                    | OFlags::CREATE
                                    | OFlags::NOFOLLOW
                                    | OFlags::CLOEXEC,
                                Mode::RUSR | Mode::WUSR,
                            )?
                            .into(),
                        );
                    }
                    12 => match self.lock.as_ref().unwrap().try_lock() {
                        Ok(()) => {}
                        Err(TryLockError::WouldBlock) => r[2] = 7,
                        Err(TryLockError::Error(e)) => {
                            self.error = e.to_string();
                            r[2] = 6;
                        }
                    },
                    13 => std::thread::sleep(std::time::Duration::from_millis(s[6])),
                    30 | 40 => self.fds.push(directory(CWD, root.join("target"))?),
                    31 => self.fds.push(directory(CWD, root)?),
                    32 => self
                        .fds
                        .push(directory(self.fds[slot - 1].as_fd(), super::STORAGE_NAME)?),
                    33 | 43 | 58 => {
                        let blocks = fs::fstatvfs(&self.fds[slot - 1])?;
                        r[1] = blocks.f_bavail;
                        r[5] = blocks.f_frsize;
                    }
                    41 => self
                        .fds
                        .push(descent(self.fds[slot - 1].as_fd(), super::STORAGE_NAME)?),
                    42 | 52 | 57 | 99 => {
                        if job == 1 {
                            self.lock.take();
                        } else {
                            self.fds.remove(slot - 1);
                        }
                    }
                    44 | 51 => {
                        pending.clear();
                        for entry in Dir::read_from(&self.fds[slot - 1])? {
                            pending.extend(entry?.file_name().to_bytes_with_nul());
                        }
                    }
                    45 | 61 => {
                        let parent = if slot == 0 {
                            CWD
                        } else {
                            self.fds[slot - 1].as_fd()
                        };
                        let st = fs::statat(parent, os(name), AtFlags::SYMLINK_NOFOLLOW)?;
                        r[1] = match FileType::from_raw_mode(st.st_mode) {
                            FileType::Directory => 1,
                            FileType::Symlink => 2,
                            _ => 0,
                        };
                        r[5] = st.st_dev as u64;
                        pending = st.st_ino.to_le_bytes().to_vec();
                    }
                    46 | 55 => self
                        .report
                        .left
                        .push(CString::new(name).unwrap().into_boxed_c_str()),
                    47 => self
                        .scan
                        .push(CString::new(name).unwrap().into_boxed_c_str()),
                    50 => self.fds.push(descend(
                        self.fds[slot - 1].as_fd(),
                        &CString::new(name).unwrap(),
                    )?),
                    53 | 54 => fs::unlinkat(
                        &self.fds[slot - 1],
                        os(name),
                        if flag == 54 {
                            AtFlags::REMOVEDIR
                        } else {
                            AtFlags::empty()
                        },
                    )?,
                    56 => {
                        let mut path = PathBuf::from("target/hourly");
                        for i in 0..s[19] - 1 {
                            let j = (s[30] + i * 4) as usize;
                            path.push(os(field(&b, s[j], s[j + 1])));
                        }
                        self.report.partial.push(path.join(os(name)));
                    }
                    59 => {
                        let change = i128::from(s[25]) - i128::from(s[24]);
                        let mut summary=format!("hourly prune: {} directories removed, free space {} -> {} bytes (change about {change:+} bytes), {} entries left alone {:?}",s[26],s[24],s[25],self.report.left.len(),self.report.left);
                        for path in &self.report.partial {
                            summary.push_str(&format!(
                                ", partly removed, stopped at a volume boundary: {path:?}"
                            ));
                        }
                        eprintln!("{summary}");
                    }
                    60 | 62 => {
                        match if flag == 60 {
                            std::path::absolute(os(name))
                        } else {
                            os(name).read_link()
                        } {
                            Ok(p) => pending = p.as_os_str().as_bytes().to_vec(),
                            Err(e) => {
                                self.error = e.to_string();
                                r[2] = 6;
                            }
                        }
                    }
                    98 => {}
                    _ => panic!("unexpected storage request {s:?}"),
                }
                Ok(())
            })();
            if let Err(e) = effect {
                self.errno = Some(e);
                self.error = e.to_string();
                r[2] = code(e);
            }
            if flag == 98 {
                s.resize(s.len().max(s[5] as usize), 0);
                b.resize(b.len().max(s[6] as usize), 0);
                b[s[9] as usize..(s[9] + s[10]) as usize].copy_from_slice(&pending);
                r[5] = s[10];
            } else if r[2] == 0 && matches!(flag, 10 | 44 | 51 | 60 | 62) {
                r[2] = 8;
                r[5] = pending.len() as u64;
            } else if r[2] == 0 && matches!(flag, 45 | 61) {
                b[s[9] as usize..s[9] as usize + 8].copy_from_slice(&pending);
            }
            reply = r;
        }
        self.state = s;
        let s = &self.state;
        self.report.directories = s[26] as usize;
        self.report.work = [s[27] as usize, s[28] as usize, s[29] as usize];
        if s[32] != 0 {
            eprintln!("hourly prune: skipped because no private targets are live");
        }
        let e = &self.error;
        let msg=match s[15] {
            0=>return Ok(()),
            10=>format!("hourly-root: use the Git worktree's top level ({e})."),
            11=>format!("hourly-lock: cannot open {} ({e}). Make the Git directory writable.",self.path.display()),
            12=>format!("hourly-lock: cannot lock the Git directory ({e}). Check its filesystem."),
            13=>"hourly-lock-busy: this checkout already has an hourly run. Retry after it exits.".into(),
            14=>"hourly-root: use the Git worktree's top level for --root.".into(),
            30=>format!("hourly-disk-space: cannot measure the volume for target/hourly ({e}). Check the volume and retry."),
            31=>format!("hourly-disk-space: {} bytes available on the volume for target/hourly. To dispatch, free disk space until {} bytes are available and retry scripts/hourly.",s[21],s[20]),
            40=>format!("hourly-storage: cannot open target/hourly ({e}). Use real directories for target/ and target/hourly."),
            41=>"hourly-storage: target/hourly left alone at a mount boundary. Keep it on the volume holding target/.".into(),
            44=>"hourly-prune: some stale targets remain at volume boundaries. Move the mounted volumes outside target/hourly and retry.".into(),
            43=>e.clone(),
            45..=47=>{
                let (label,path)=protected[s[38] as usize-1];
                if s[15]==46 {
                    format!("{label} {path:?} uses an hourly entry due for pruning. Move the destination outside stale targets before retrying")
                }else{
                    let reason=if s[15]==47 {std::io::Error::from(Errno::LOOP).to_string()} else {e.clone()};
                    format!("{label} {path:?} cannot be resolved ({reason})")
                }
            }
            _=>format!("storage protocol error {}",s[15])
        };
        if job == 2 && s[20] == 1 && matches!(s[15], 43 | 45..=47) {
            return Err(format!("hourly-prune: cannot prune target/hourly ({msg}). Check the reported path before retrying."));
        }
        Err(msg)
    }
}

pub(super) fn lock(root: &Path) -> std::result::Result<File, String> {
    let mut d = Driver::default();
    d.run(1, root, root.as_os_str().as_bytes(), normal, &[])?;
    Ok(d.lock.unwrap())
}

pub(super) fn check_free_space(root: &Path, minimum: u64) -> std::result::Result<(), String> {
    Driver::default().run(3, root, &minimum.to_le_bytes(), normal, &[])
}

pub(super) fn open(root: &Path) -> std::result::Result<Option<OwnedFd>, String> {
    let mut d = Driver::default();
    d.run(2, root, &[0; 24], normal, &[])?;
    Ok(d.fds.pop())
}

#[cfg(test)]
fn dispatch_volume(target: OwnedFd, child: &str) -> Result<OwnedFd> {
    let mut d = Driver::default();
    let mut s = [0; 64];
    let input = 0u64.to_le_bytes();
    lo_storage_step(0, 3, &input, &mut s, &mut [], &[]).unwrap();
    let ack = [s[1], 0, 0, s[2], s[3], 0];
    lo_storage_step(1, 3, &input, &mut s, &mut [], &ack).unwrap();
    assert_eq!(s[4], 32);
    let opened = directory(target.as_fd(), child);
    let reply = [
        s[1],
        0,
        opened.as_ref().err().copied().map_or(0, code),
        s[2],
        s[3],
        0,
    ];
    lo_storage_step(1, 3, &input, &mut s, &mut [], &reply).unwrap();
    d.fds.push(target);
    if s[4] == 33 && s[2] == 1 {
        Ok(d.fds.pop().unwrap())
    } else {
        opened
    }
}

fn project(mode: u64, policy: u64, live: &[&str], protected: &[(&str, &Path)]) -> Vec<u8> {
    let mut bytes: Vec<_> = [mode, policy, live.len() as u64]
        .into_iter()
        .flat_map(u64::to_le_bytes)
        .collect();
    for name in live
        .iter()
        .map(|v| v.as_bytes())
        .chain(protected.iter().map(|v| v.1.as_os_str().as_bytes()))
    {
        bytes.extend(name);
        bytes.push(0);
    }
    bytes
}

pub(super) fn prune_before_run(
    root: &Path,
    cache: &Path,
    units: &crate::units::Units,
    targets: &[String],
    pruning: super::Pruning,
) -> std::result::Result<(), String> {
    let mut buf = [0; 1024];
    let n = lo_storage_destinations(&mut buf).unwrap();
    let mut fields = buf[..n as usize].split(|b| *b == 0);
    let mut paths = vec![units.target.clone(), units.build.clone()];
    let mut labels = Vec::new();
    for label in fields.by_ref().take(2) {
        labels.push(std::str::from_utf8(label).unwrap());
    }
    while let Some(label) = fields.next().filter(|s| !s.is_empty()) {
        labels.push(std::str::from_utf8(label).unwrap());
        let base = match fields.next().unwrap() {
            b"cache" => cache,
            b"root" => root,
            _ => unreachable!(),
        };
        paths.push(base.join(os(fields.next().unwrap())));
    }
    let protected: Vec<_> = labels
        .into_iter()
        .zip(paths.iter().map(PathBuf::as_path))
        .collect();
    let live: Vec<_> = targets.iter().map(String::as_str).collect();
    let policy = match pruning {
        super::Pruning::BeforeRun => 0,
        super::Pruning::Skip => 1,
        super::Pruning::Only => 2,
    };
    Driver::default().run(
        2,
        root,
        &project(1, policy, &live, &protected),
        normal,
        &protected,
    )
}

pub(super) fn prune(
    hourly: OwnedFd,
    live: &HashSet<&str>,
    protected: &[(&str, &Path)],
) -> std::io::Result<Pruned> {
    prune_with(hourly, live, protected, normal)
}

fn prune_with(
    hourly: OwnedFd,
    live: &HashSet<&str>,
    protected: &[(&str, &Path)],
    descend: Descend,
) -> std::io::Result<Pruned> {
    let mut d = Driver::default();
    d.fds.push(hourly);
    let live: Vec<_> = live.iter().copied().collect();
    d.run(
        2,
        Path::new(""),
        &project(2, 0, &live, protected),
        descend,
        protected,
    )
    .map_err(|msg| {
        if d.state[15] == 43 {
            d.errno.unwrap().into()
        } else {
            std::io::Error::other(msg)
        }
    })?;
    Ok(d.report)
}

#[cfg(test)]
impl Pruned {
    fn scan(&mut self, dir: impl AsFd) -> Result<Vec<Box<CStr>>> {
        let mut d = Driver::default();
        d.fds.push(rustix::io::dup(dir)?);
        d.run(2, Path::new(""), &project(3, 0, &[], &[]), normal, &[])
            .map_err(|_| d.errno.unwrap())?;
        for (count, n) in self.work.iter_mut().zip(d.report.work) {
            *count += n;
        }
        Ok(d.scan)
    }
}

#[cfg(test)]
#[path = "storage_tests.rs"]
mod tests;

use crate::xtc;
use exact_toolchain::{local::directory, release::sync_after_replace, Refusal, Result};
use ring::rand::{SecureRandom, SystemRandom};
use rustix::{
    fs::{mkdirat, openat, renameat, statat, unlinkat, AtFlags, Mode, OFlags},
    io::Errno,
};
use std::{fs::File, io::Write, path::Path};

pub(super) enum Held {
    Nothing,
    File(u64),
    Other,
}

type Job = [u64; 7];
fn step(job: &mut Job, action: u32, event: u32, value: u64) -> u32 {
    let op = xtc::xtc_publish_stage(action, event, job[1], value, job).unwrap();
    assert_ne!(op, 255);
    op
}
pub(super) fn look(dir: &File, path: &Path) -> Result<Held> {
    let mut job = [0; 7];
    assert_eq!(step(&mut job, 5, 0, 0), 10);
    let seen = statat(dir, path, AtFlags::SYMLINK_NOFOLLOW);
    let (event, value) = match &seen {
        Ok(s) => (0, s.st_mode as u64),
        Err(e) if *e == Errno::NOENT => (3, 0),
        Err(_) => (1, 0),
    };
    assert_eq!(step(&mut job, 1, event, value), 0);
    match job[2] {
        4 => Ok(Held::Nothing),
        5 => Ok(Held::File(seen.unwrap().st_size as u64)),
        6 => Ok(Held::Other),
        1 => Err(super::io(seen.err().unwrap())),
        _ => unreachable!(),
    }
}
pub(super) fn create_commits(dir: &File) -> Result<File> {
    let mut job = [0; 7];
    let name = Path::new("commits");
    assert_eq!(step(&mut job, 6, 0, 0), 11);
    let created = mkdirat(dir, name, Mode::from_bits_truncate(job[6] as _));
    let event = match created {
        Ok(()) => 0,
        Err(Errno::EXIST) => 4,
        Err(_) => 1,
    };
    match step(&mut job, 1, event, 0) {
        0 => Err(super::io(created.unwrap_err())),
        12 => {
            let opened = directory(dir, name);
            assert_eq!(step(&mut job, 1, opened.is_err() as u32, 0), 0);
            opened
        }
        _ => unreachable!(),
    }
}
pub(super) struct Staged<'a> {
    root: &'a File,
    name: String,
    job: Job,
}
impl<'a> Staged<'a> {
    pub(super) fn new(root: &'a File, bytes: &[u8]) -> Result<Self> {
        let mut job = [0; 7];
        let mut op = step(&mut job, 0, 0, bytes.len() as u64);
        let mut id = [0; 16];
        let mut name = String::new();
        let mut file: Option<File> = None;
        let mut failure = None;
        loop {
            let mut n = 0;
            let event = match op {
                1 => SystemRandom::new().fill(&mut id).is_err() as u32,
                2 => {
                    name = crate::xtc_publish::name(&id);
                    match openat(
                        root,
                        name.as_str(),
                        OFlags::WRONLY
                            | OFlags::CREATE
                            | OFlags::EXCL
                            | OFlags::NOFOLLOW
                            | OFlags::CLOEXEC,
                        Mode::from_bits_truncate(job[6] as _),
                    ) {
                        Ok(f) => {
                            file = Some(File::from(f));
                            exact_toolchain::release::observe("write", "stage", bytes.len());
                            0
                        }
                        Err(e) => {
                            failure = Some(super::io(e));
                            1
                        }
                    }
                }
                3 => match file.as_mut().unwrap().write(&bytes[job[4] as usize..]) {
                    Ok(written) => {
                        n = written as u64;
                        0
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::Interrupted => 5,
                    Err(e) => {
                        failure = Some(super::io(e));
                        1
                    }
                },
                4 => match file.as_ref().unwrap().sync_all() {
                    Ok(()) => 0,
                    Err(e) => {
                        failure = Some(super::io(e));
                        1
                    }
                },
                5 => {
                    drop(file.take());
                    0
                }
                9 => unlinkat(root, name.as_str(), AtFlags::empty()).is_err() as u32,
                13 => return Ok(Self { root, name, job }),
                0 => {
                    return Err(match job[2] {
                        1 => failure.unwrap(),
                        3 => super::io("cannot name publication stage"),
                        7 => super::io("failed to write whole buffer"),
                        _ => unreachable!(),
                    })
                }
                _ => unreachable!(),
            };
            op = step(&mut job, 1, event, n);
        }
    }
    fn finish(&mut self, action: u32, dest: &File, path: &Path) -> Result<()> {
        let mut op = step(&mut self.job, action, 0, 0);
        let mut failure = None;
        while op != 0 {
            let event = match op {
                6 | 7 => match renameat(
                    self.root,
                    self.name.as_str(),
                    if op == 6 { dest } else { self.root },
                    path,
                ) {
                    Ok(()) => 0,
                    Err(e) => {
                        failure = Some(super::io(e));
                        if e == Errno::ISDIR {
                            2
                        } else {
                            1
                        }
                    }
                },
                8 => match sync_after_replace(self.root, "head.json") {
                    Ok(()) => 0,
                    Err(e) => {
                        failure = Some(e);
                        1
                    }
                },
                9 => unlinkat(self.root, self.name.as_str(), AtFlags::empty()).is_err() as u32,
                _ => unreachable!(),
            };
            op = step(&mut self.job, 1, event, 0);
        }
        match self.job[2]{
            0=>Ok(()),1=>Err(failure.unwrap()),
            2=>Err(Refusal::new("toolchain.head-invalid","remove the directory at head.json under the origin, then run --repair-head ORIGIN PRIVATE_KEY_DER")),
            _=>unreachable!()
        }
    }
    pub(super) fn install(mut self, dest: &File, path: &Path) -> Result<()> {
        self.finish(2, dest, path)
    }
    pub(super) fn replace(mut self, path: &Path) -> Result<()> {
        let root = self.root;
        self.finish(3, root, path)
    }
}
impl Drop for Staged<'_> {
    fn drop(&mut self) {
        if self.job[0] == 13 {
            let root = self.root;
            let _ = self.finish(4, root, Path::new(""));
        }
    }
}

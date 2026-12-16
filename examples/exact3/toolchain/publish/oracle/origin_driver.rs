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

// The host lends initialized words, a name buffer and one OS file.
// K owns the generation, role, operation, cleanup and visibility.
type Job = [u64; 9];
fn text(tag: u32) -> String {
    let mut bytes = [0; 128];
    let n = xtc::xtc_stage_text(tag, &mut bytes).unwrap();
    assert!(n > 0);
    String::from_utf8(bytes[..n as usize].to_vec()).unwrap()
}
fn stage_name(bytes: &[u8; 41]) -> &str {
    std::str::from_utf8(bytes).unwrap()
}
fn step(job: &mut Job, action: u32, event: u32, value: u64) -> u32 {
    let op = xtc::xtc_publish_stage(action, event, job[1], value, job).unwrap();
    assert_ne!(op, 255);
    op
}
pub(super) fn look(dir: &File, path: &Path) -> Result<Held> {
    let mut job = [0; 9];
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
    let mut job = [0; 9];
    let component = text(11);
    let name = Path::new(&component);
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
    name: [u8; 41],
    job: Job,
}
impl<'a> Staged<'a> {
    pub(super) fn new(root: &'a File, bytes: &[u8]) -> Result<Self> {
        let mut job = [0; 9];
        let mut op = step(&mut job, 0, 0, bytes.len() as u64);
        let mut id = [0; 16];
        let mut name = [0; 41];
        let mut file: Option<File> = None;
        let mut failure = None;
        loop {
            let mut n = 0;
            let event = match op {
                1 => SystemRandom::new().fill(&mut id).is_err() as u32,
                2 => {
                    assert!(xtc::xtc_publish_name(&id, &mut name).unwrap());
                    match openat(
                        root,
                        stage_name(&name),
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
                9 => unlinkat(root, stage_name(&name), AtFlags::empty()).is_err() as u32,
                13 => return Ok(Self { root, name, job }),
                0 => {
                    return Err(match job[2] {
                        1 => failure.unwrap(),
                        3 => super::io(text(3)),
                        7 => super::io(text(7)),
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
        // A consumed lease has no pending effects when Drop runs.
        if op == 0 {
            return Ok(());
        }
        let mut failure = None;
        while op != 0 {
            let event = match op {
                6 | 7 => match renameat(
                    self.root,
                    stage_name(&self.name),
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
                8 => match sync_after_replace(self.root, &text(8)) {
                    Ok(()) => 0,
                    Err(e) => {
                        failure = Some(e);
                        1
                    }
                },
                9 => unlinkat(self.root, stage_name(&self.name), AtFlags::empty()).is_err() as u32,
                _ => unreachable!(),
            };
            op = step(&mut self.job, 1, event, 0);
        }
        match self.job[2] {
            0 => Ok(()),
            1 => Err(failure.unwrap()),
            2 => Err(Refusal::new("toolchain.head-invalid", text(2))),
            _ => unreachable!(),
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
        let root = self.root;
        let _ = self.finish(4, root, Path::new(""));
    }
}

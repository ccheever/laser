#![forbid(unsafe_code)]
use crate::k::*;
use exact_game_host::Refusal;
use std::borrow::Cow;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

pub struct SaveStore {
    dir: PathBuf,
    stem: String,
    inhibit: AtomicBool,
    _lock: File,
}

fn stem(name: &str) -> String {
    let mut raw = name.as_bytes();
    let mut out = Vec::new();
    loop {
        let n = aw_chunk(raw.len() as u64).unwrap() as usize;
        if n == 0 {
            break;
        }
        let at = out.len();
        out.resize(at + 3 * n, 0);
        let used = aw_stem_chunk(&raw[..n], &mut out[at..]).unwrap();
        out.truncate(at + usize::try_from(used).unwrap());
        raw = &raw[n..];
    }
    String::from_utf8(out).unwrap()
}

fn equal(mut a: &[u8], mut b: &[u8]) -> bool {
    let mut same = true;
    loop {
        match aw_compare(a.len() as u64, b.len() as u64, same).unwrap() {
            0 => return false,
            1 => return true,
            2 => {
                let n = aw_chunk(a.len() as u64).unwrap() as usize;
                same = aw_equal(&a[..n], &b[..n]).unwrap();
                a = &a[n..];
                b = &b[n..];
            }
            _ => unreachable!(),
        }
    }
}

struct Io<'a> {
    dir: &'a Path,
    stem: Cow<'a, str>,
    surface: &'a str,
    file: Option<File>,
    loaded: Option<Vec<u8>>,
}

impl Io<'_> {
    fn path(&self, slot: u32, lock: bool, partial: bool) -> PathBuf {
        let mut buf = [0; 25];
        let n = aw_suffix(slot, lock, partial, &mut buf).unwrap();
        self.dir
            .join(self.stem.to_string() + std::str::from_utf8(&buf[..n as usize]).unwrap())
    }

    fn perform(
        &mut self,
        s: AwStore,
        bytes: &[u8],
        inhibit: &AtomicBool,
    ) -> io::Result<(u32, bool)> {
        match s.request {
            1 => fs::create_dir_all(self.dir)?,
            2 => {
                self.file = Some(
                    OpenOptions::new()
                        .create(true)
                        .truncate(false)
                        .write(true)
                        .open(self.path(0, true, false))?,
                )
            }
            3 => match self.file.as_ref().unwrap().try_lock() {
                Ok(()) => (),
                Err(TryLockError::WouldBlock) => return Ok((2, false)),
                Err(TryLockError::Error(e)) => return Err(e),
            },
            4 => self.loaded = Some(fs::read(self.path(0, false, false))?),
            5 => {
                return Ok((
                    u32::from(!self.path(s.slot, false, false).try_exists()?),
                    false,
                ))
            }
            6 => {
                let old = fs::read(self.path(s.slot, false, false))?;
                return Ok((0, equal(&old, bytes)));
            }
            7 => self.file = Some(File::create(self.path(s.slot, false, true))?),
            8 => self.file.as_mut().unwrap().write_all(bytes)?,
            9 | 13 => self.file.as_ref().unwrap().sync_all()?,
            10 | 23 => drop(self.file.take()),
            11 => fs::rename(
                self.path(s.slot, false, true),
                self.path(s.slot, false, false),
            )?,
            12 => self.file = Some(File::open(self.dir)?),
            20 => self.stem = Cow::Owned(stem(self.surface)),
            21 => return Ok((0, inhibit.load(Ordering::SeqCst))),
            22 => inhibit.store(true, Ordering::SeqCst),
            _ => unreachable!(),
        }
        Ok((0, false))
    }

    fn drive(&mut self, op: u32, bytes: &[u8], inhibit: &AtomicBool) -> Result<(), Refusal> {
        let mut s = aw_transaction(op).unwrap();
        let mut why = String::new();
        while s.request != 0 {
            let (code, same) = self.perform(s, bytes, inhibit).unwrap_or_else(|error| {
                why = error.to_string();
                (
                    if error.kind() == ErrorKind::NotFound {
                        1
                    } else {
                        3
                    },
                    false,
                )
            });
            s = aw_complete(s, code, same).unwrap();
        }
        if s.failure != 0 {
            let mut message = String::new();
            let mut buf = [0; 128];
            for part in 0.. {
                match aw_failure_part(s.failure, part, &mut buf).unwrap() {
                    0 => break,
                    -1 => message.push_str(&self.dir.display().to_string()),
                    -2 => message.push_str(&self.path(0, false, false).display().to_string()),
                    -3 => message.push_str(self.surface),
                    -4 => message.push_str(&why),
                    n => message.push_str(std::str::from_utf8(&buf[..n as usize]).unwrap()),
                }
            }
            return Err(Refusal(message));
        }
        Ok(())
    }
}

impl SaveStore {
    pub fn open(dir: &Path, surface: &str) -> Result<Self, Refusal> {
        let mut io = Io {
            dir,
            stem: Cow::Borrowed(""),
            surface,
            file: None,
            loaded: None,
        };
        let inhibit = AtomicBool::new(false);
        io.drive(1, &[], &inhibit)?;
        Ok(Self {
            dir: dir.to_owned(),
            _lock: io.file.unwrap(),
            stem: io.stem.into_owned(),
            inhibit,
        })
    }
    fn io(&self) -> Io<'_> {
        Io {
            dir: &self.dir,
            stem: Cow::Borrowed(&self.stem),
            surface: "",
            file: None,
            loaded: None,
        }
    }
    pub fn load(&self) -> Result<Option<Vec<u8>>, Refusal> {
        let mut io = self.io();
        io.drive(2, &[], &self.inhibit)?;
        Ok(io.loaded)
    }
    pub fn keep(&self, bytes: &[u8]) -> Result<(), Refusal> {
        self.io().drive(3, bytes, &self.inhibit)
    }
    pub fn set_aside(&self, bytes: &[u8]) -> Result<(), Refusal> {
        self.io().drive(4, bytes, &self.inhibit)
    }
}

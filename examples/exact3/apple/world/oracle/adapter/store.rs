#![forbid(unsafe_code)]
use crate::k::*;
use exact_game_host::Refusal;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

pub struct SaveStore {
    dir: PathBuf,
    stem: String,
    surface: String,
    inhibit: AtomicBool,
    _lock: File,
}

fn stem(name: &str) -> String {
    let mut buf = vec![0; name.len() * 3];
    let n = aw_stem(name.as_bytes(), &mut buf).unwrap();
    buf.truncate(n.try_into().unwrap());
    String::from_utf8(buf).unwrap()
}

struct Io<'a> {
    dir: &'a Path,
    stem: &'a str,
    surface: &'a str,
    file: Option<File>,
    loaded: Option<Vec<u8>>,
}

impl Io<'_> {
    fn path(&self, slot: u32, lock: bool, partial: bool) -> PathBuf {
        let mut buf = [0; 25];
        let n = aw_suffix(slot, lock, partial, &mut buf).unwrap();
        self.dir
            .join(self.stem.to_owned() + std::str::from_utf8(&buf[..n as usize]).unwrap())
    }

    fn perform(&mut self, s: AwStore, bytes: &[u8]) -> io::Result<(u32, bool)> {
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
                return Ok((0, aw_equal(&old, bytes).unwrap()));
            }
            7 => self.file = Some(File::create(self.path(s.slot, false, true))?),
            8 => self.file.as_mut().unwrap().write_all(bytes)?,
            9 | 13 => self.file.as_ref().unwrap().sync_all()?,
            10 => drop(self.file.take()),
            11 => fs::rename(
                self.path(s.slot, false, true),
                self.path(s.slot, false, false),
            )?,
            12 => self.file = Some(File::open(self.dir)?),
            _ => unreachable!(),
        }
        Ok((0, false))
    }

    fn drive(&mut self, op: u32, bytes: &[u8], inhibit: &AtomicBool) -> Result<(), Refusal> {
        let mut s = aw_store_begin(op, inhibit.load(Ordering::SeqCst)).unwrap();
        let mut why = String::new();
        while s.request != 0 {
            let (code, same) = self.perform(s, bytes).unwrap_or_else(|error| {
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
            s = aw_store_step(s, code, same).unwrap();
        }
        if s.inhibit {
            inhibit.store(true, Ordering::SeqCst);
        }
        if s.failure != 0 {
            let dir = self.dir.display().to_string();
            let save = self.path(0, false, false).display().to_string();
            let mut buf =
                vec![0; dir.len() * 2 + save.len() + self.surface.len() * 2 + why.len() + 256];
            let n = aw_failure(
                s.failure,
                dir.as_bytes(),
                save.as_bytes(),
                self.surface.as_bytes(),
                why.as_bytes(),
                &mut buf,
            )
            .unwrap();
            buf.truncate(n as usize);
            return Err(Refusal(String::from_utf8(buf).unwrap()));
        }
        Ok(())
    }
}

impl SaveStore {
    pub fn open(dir: &Path, surface: &str) -> Result<Self, Refusal> {
        let stem = stem(surface);
        let mut io = Io {
            dir,
            stem: &stem,
            surface,
            file: None,
            loaded: None,
        };
        let inhibit = AtomicBool::new(false);
        io.drive(1, &[], &inhibit)?;
        Ok(Self {
            dir: dir.to_owned(),
            surface: surface.into(),
            _lock: io.file.unwrap(),
            stem,
            inhibit,
        })
    }
    fn io(&self) -> Io<'_> {
        Io {
            dir: &self.dir,
            stem: &self.stem,
            surface: &self.surface,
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

use crate::k;
use exact_game_host::Refusal;
use std::fs;
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct SaveSeq {
    pub mount_id: u64,
    pub seq: u64,
}
impl SaveSeq {
    fn packet(self) -> k::GaSeq {
        k::GaSeq {
            mount: self.mount_id,
            serial: self.seq,
            valid: true,
        }
    }
}
fn sequence(s: k::GaSeq) -> SaveSeq {
    SaveSeq {
        mount_id: s.mount,
        seq: s.serial,
    }
}
const HEADER_LEN: usize = 24;
fn read_header(reader: impl Read) -> io::Result<Vec<u8>> {
    let mut dst = Vec::with_capacity(HEADER_LEN);
    reader.take(HEADER_LEN as u64).read_to_end(&mut dst)?;
    Ok(dst)
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mounted {
    pub kept: Option<Vec<u8>>,
    pub mount_id: u64,
}
#[derive(Clone, Debug)]
pub struct AtomicSaveWriter {
    dir: PathBuf,
    game_name: String,
    last_written: SaveSeq,
}

impl AtomicSaveWriter {
    fn path(&self, suffix: &str) -> PathBuf {
        self.dir.join(format!("{}.{suffix}", self.game_name))
    }
    fn lock_file(&self) -> io::Result<fs::File> {
        fs::File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.path("lock"))
    }
    #[cfg(test)]
    fn lock(&self) -> Result<fs::File, Refusal> {
        let file = self
            .lock_file()
            .map_err(|e| Refusal(format!("open Android save lock failed: {e}")))?;
        let mut state = k::ga_begin(1, &Default::default(), &Default::default()).unwrap();
        loop {
            let code = match lock_once(&file) {
                Ok(()) => 0,
                Err(e) if e.kind() == ErrorKind::Interrupted => 3,
                Err(e) => return Err(Refusal(format!("lock Android save failed: {e}"))),
            };
            state = k::ga_save(&state, code, &Default::default()).unwrap();
            if state.request != 1 {
                return Ok(file);
            }
        }
    }
    pub fn open(dir: impl AsRef<Path>, game_name: impl Into<String>) -> Result<Self, Refusal> {
        let mut writer = Self {
            dir: dir.as_ref().into(),
            game_name: game_name.into(),
            last_written: SaveSeq::default(),
        };
        writer.last_written = sequence(
            writer
                .drive(4, SaveSeq::default(), &[], read_header)?
                .0
                .latest,
        );
        Ok(writer)
    }
    pub fn open_mount(
        dir: impl AsRef<Path>,
        game_name: impl Into<String>,
    ) -> Result<(Self, Mounted), Refusal> {
        let mut writer = Self::open(dir, game_name)?;
        let (s, kept) = writer.drive(1, SaveSeq::default(), &[], read_header)?;
        writer.last_written = sequence(s.latest);
        Ok((
            writer,
            Mounted {
                kept,
                mount_id: s.reservation,
            },
        ))
    }
    #[cfg(test)]
    fn persisted(
        &self,
        read: impl FnOnce(fs::File) -> io::Result<Vec<u8>>,
    ) -> Result<SaveSeq, Refusal> {
        self.drive(0, SaveSeq::default(), &[], read)
            .map(|(s, _)| sequence(s.latest))
    }
    fn temp(&self, seq: SaveSeq, bytes: &[u8]) -> io::Result<()> {
        let mut packet = vec![0; HEADER_LEN];
        assert!(k::ga_encode(&seq.packet(), &mut packet).unwrap());
        packet.extend_from_slice(bytes);
        fs::write(self.path("envelope.tmp"), packet)
    }
    fn rename(&self) -> io::Result<()> {
        fs::rename(self.path("envelope.tmp"), self.path("envelope"))
    }
    #[cfg(test)]
    fn publish(&self, seq: SaveSeq, bytes: &[u8]) -> Result<(), Refusal> {
        self.temp(seq, bytes)
            .map_err(|e| Refusal(format!("write temp save failed: {e}")))?;
        self.rename()
            .map_err(|e| Refusal(format!("rename save failed: {e}")))
    }
    fn drive(
        &self,
        mode: u32,
        seq: SaveSeq,
        bytes: &[u8],
        read: impl FnOnce(fs::File) -> io::Result<Vec<u8>>,
    ) -> Result<(k::GaSave, Option<Vec<u8>>), Refusal> {
        let mut s = k::ga_begin(mode, &self.last_written.packet(), &seq.packet()).unwrap();
        let mut header = Some(read);
        let mut lock = None;
        let mut kept = None;
        let mut old = Vec::new();
        let mut failure = None;
        while s.request != 0 {
            let q = s.request;
            let mut value = k::GaSeq::default();
            let result = match q {
                17 => fs::create_dir_all(&self.dir),
                1 => {
                    if lock.is_none() {
                        lock =
                            Some(self.lock_file().map_err(|e| {
                                Refusal(format!("open Android save lock failed: {e}"))
                            })?);
                    }
                    lock_once(lock.as_ref().unwrap())
                }
                2 => fs::File::open(self.path("envelope"))
                    .and_then(header.take().unwrap())
                    .map(|v| value = k::ga_header(&v).unwrap()),
                3 | 10 => fs::read_to_string(self.path(if q == 3 { "seq" } else { "mounts" }))
                    .map(|v| value = k::ga_number(v.as_bytes(), q == 3).unwrap()),
                4 => fs::metadata(self.path("save")).map(drop),
                5 => fs::read(self.path("save")).map(|v| old = v),
                6 => self.temp(sequence(s.latest), &old),
                18 => self.rename(),
                7 | 8 => fs::remove_file(self.path(if q == 7 { "seq" } else { "save" })),
                9 => {
                    kept = self.read_latest();
                    Ok(())
                }
                11 => {
                    let mut line = [0; 21];
                    let n = k::base_digits(s.reservation, false, &mut line).unwrap() as usize;
                    line[n] = 10;
                    fs::write(self.path("mounts.tmp"), &line[..=n])
                }
                12 => fs::rename(self.path("mounts.tmp"), self.path("mounts")),
                13 => self.temp(seq, bytes),
                14 => self.rename(),
                15 => fs::write(self.path("aside.tmp"), bytes),
                16 => fs::rename(
                    self.path("aside.tmp"),
                    self.path(&format!("aside-{}-{}.save", seq.mount_id, seq.seq)),
                ),
                _ => unreachable!(),
            };
            let reply = match result {
                Ok(()) => 0,
                Err(e) if q == 1 && e.kind() == ErrorKind::Interrupted => 3,
                Err(e)
                    if matches!(q, 2 | 3 | 4 | 7 | 8 | 10) && e.kind() == ErrorKind::NotFound =>
                {
                    1
                }
                Err(e) => {
                    failure = Some(e);
                    2
                }
            };
            s = k::ga_save(&s, reply, &value).unwrap();
        }
        drop(lock);
        let path = |suffix| self.path(suffix).display().to_string();
        let newest = sequence(s.latest);
        let why = match s.error {
            0 => return Ok((s, kept)),
            20 => format!("refused stale save sequence {seq:?} (newest written is {newest:?})"),
            21 => format!(
                "{} does not begin with its save header; set it aside and reopen the game",
                path("envelope")
            ),
            22 => format!(
                "{} is not a `mount:seq` line; set the legacy save aside and reopen the game",
                path("seq")
            ),
            23 => format!(
                "{} is not a number line; remove it and reopen the game",
                path("mounts")
            ),
            24 => "mount numbers exhausted; clear the game's saves".into(),
            q => {
                let e = failure.unwrap();
                let action = match q {
                    2 | 3 | 4 | 5 | 10 => {
                        let suffix = match q {
                            2 => "envelope",
                            3 => "seq",
                            10 => "mounts",
                            _ => "save",
                        };
                        return Err(Refusal(format!("read {} failed: {e}", path(suffix))));
                    }
                    1 => "lock Android save",
                    17 => "create Android save dir",
                    7 | 8 => "remove the migrated legacy save",
                    11 => "write the mount reservation",
                    12 => "rename the mount reservation",
                    6 | 13 => "write temp save",
                    14 | 18 => "rename save",
                    15 => "write aside temp save",
                    16 => "rename aside save",
                    _ => unreachable!(),
                };
                format!("{action} failed: {e}")
            }
        };
        Err(Refusal(why))
    }
    pub fn last_written(&self) -> SaveSeq {
        self.last_written
    }
    pub fn write_envelope(
        &mut self,
        seq: SaveSeq,
        bytes: &[u8],
        aside: Option<&Refusal>,
    ) -> Result<(), Refusal> {
        self.write_reading(seq, bytes, aside, read_header)
    }
    fn write_reading(
        &mut self,
        seq: SaveSeq,
        bytes: &[u8],
        aside: Option<&Refusal>,
        read: impl FnOnce(fs::File) -> io::Result<Vec<u8>>,
    ) -> Result<(), Refusal> {
        let (s, _) = self.drive(2 + u32::from(aside.is_some()), seq, bytes, read)?;
        self.last_written = sequence(s.local);
        Ok(())
    }
    pub fn read_latest(&self) -> Option<Vec<u8>> {
        let mut bytes = fs::read(self.path("envelope")).ok()?;
        k::ga_header(&bytes)
            .unwrap()
            .valid
            .then(|| bytes.split_off(HEADER_LEN))
    }
}

#[cfg(any(target_os = "android", target_os = "linux"))]
fn lock_once(file: &fs::File) -> io::Result<()> {
    rustix::fs::flock(file, rustix::fs::FlockOperation::LockExclusive).map_err(io::Error::from)
}
#[cfg(not(any(target_os = "android", target_os = "linux")))]
fn lock_once(file: &fs::File) -> io::Result<()> {
    file.lock()
}

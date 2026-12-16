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

pub(crate) fn leaf(game: &str, op: u32, seq: SaveSeq) -> String {
    let mut dst = vec![0; game.len() + 64];
    let n = k::ga_leaf(game.as_bytes(), op, &seq.packet(), &mut dst).unwrap();
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

impl AtomicSaveWriter {
    fn path(&self, op: u32) -> PathBuf {
        self.dir.join(leaf(&self.game_name, op, SaveSeq::default()))
    }
    fn failure(&self, op: u32, offer: SaveSeq, latest: k::GaSeq, detail: String) -> Refusal {
        let path = self.path(op).display().to_string();
        let mut dst = vec![0; path.len() + detail.len() + 256];
        let n = k::ga_reason(
            op,
            &offer.packet(),
            &latest,
            path.as_bytes(),
            detail.as_bytes(),
            &mut dst,
        )
        .unwrap();
        dst.truncate(n as usize);
        Refusal(String::from_utf8(dst).unwrap())
    }
    fn lock_file(&self) -> io::Result<fs::File> {
        fs::File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.path(1))
    }
    #[cfg(test)]
    fn lock(&self) -> Result<fs::File, Refusal> {
        let file = self
            .lock_file()
            .map_err(|e| self.failure(19, SaveSeq::default(), Default::default(), e.to_string()))?;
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
        fs::write(self.path(13), packet)
    }
    fn rename(&self) -> io::Result<()> {
        fs::rename(self.path(13), self.path(2))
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
                        lock = Some(self.lock_file().map_err(|e| {
                            self.failure(19, SaveSeq::default(), Default::default(), e.to_string())
                        })?);
                    }
                    lock_once(lock.as_ref().unwrap())
                }
                2 => fs::File::open(self.path(2))
                    .and_then(header.take().unwrap())
                    .map(|v| value = k::ga_header(&v).unwrap()),
                3 | 10 => fs::read_to_string(self.path(q))
                    .map(|v| value = k::ga_number(v.as_bytes(), q == 3).unwrap()),
                4 => fs::metadata(self.path(4)).map(drop),
                5 => fs::read(self.path(4)).map(|v| old = v),
                6 => self.temp(sequence(s.latest), &old),
                18 => self.rename(),
                7 | 8 => fs::remove_file(self.path(q)),
                9 => {
                    kept = self.read_latest();
                    Ok(())
                }
                11 => {
                    let mut line = [0; 21];
                    let n = k::base_digits(s.reservation, false, &mut line).unwrap() as usize;
                    line[n] = 10;
                    fs::write(self.path(11), &line[..=n])
                }
                12 => fs::rename(self.path(11), self.path(10)),
                13 => self.temp(seq, bytes),
                14 => self.rename(),
                15 => fs::write(self.path(15), bytes),
                16 => fs::rename(self.path(15), self.dir.join(leaf(&self.game_name, 16, seq))),
                _ => unreachable!(),
            };
            let reply = match result {
                Ok(()) => 0,
                Err(err) => {
                    let code = k::ga_io_code(
                        q,
                        err.kind() == ErrorKind::NotFound,
                        err.kind() == ErrorKind::Interrupted,
                    )
                    .unwrap();
                    failure = Some(err);
                    code
                }
            };
            s = k::ga_save(&s, reply, &value).unwrap();
        }
        drop(lock);
        if s.error == 0 {
            return Ok((s, kept));
        }
        Err(self.failure(
            s.error,
            seq,
            s.latest,
            failure.map(|e| e.to_string()).unwrap_or_default(),
        ))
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
        let mut bytes = fs::read(self.path(2)).ok()?;
        k::ga_header(&bytes[..bytes.len().min(HEADER_LEN)])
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

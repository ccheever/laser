use crate::api::{self, ProvenanceExpired};
use archive_ffi as k;
use exact_engine_api::{CapabilityInfo, Kind, Recovery, Ticket};
use rustix::{
    fs::{fstat, openat, unlinkat, AtFlags, FileType, Mode, OFlags},
    io::Errno,
};
use std::{
    fs::{self, DirBuilder, File},
    io::{Read, Write},
    os::unix::fs::DirBuilderExt,
    path::PathBuf,
    sync::{Mutex, OnceLock},
};

mod values;
use values::Tape;

#[derive(Clone)]
pub(crate) struct Abandoned {
    pub(crate) capability: CapabilityInfo,
    pub(crate) why: api::Requested,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum AbandonedLookup {
    Found(Box<api::Requested>),
    Expired(ProvenanceExpired),
    SpillUnreadable,
    NotFound,
}

fn kind(c: &CapabilityInfo) -> u32 {
    match c.kind {
        Kind::OneShot => 0,
        Kind::Subscription => 1,
        Kind::Durable(Recovery::Idempotent) => 2,
        Kind::Durable(Recovery::Unknown) => 3,
    }
}

struct SpillHandle {
    path: PathBuf,
    dir_fd: File,
}
#[cfg(test)]
struct SegmentStats {
    count: u64,
}
#[cfg(test)]
pub(crate) const RAM_CAP: usize = 1024;
#[cfg(test)]
pub(crate) const DISK_CAP_BYTES: u64 = 16777216;

pub(crate) struct AbandonedStore {
    state: Mutex<Vec<u64>>,
    pool: Vec<u64>,
    // A get_ram projection lasts until the next exclusive write.
    // K can also assign the slot a typed value outside the ABI range.
    borrows: Vec<OnceLock<Abandoned>>,
    spill: Option<SpillHandle>,
    #[cfg(test)]
    active_segment: usize,
    #[cfg(test)]
    segments: [SegmentStats; 2],
}

fn project(s: &[u64], pool: &[u64], slot: u32) -> Tape {
    let length = k::ses_archive_extent(s, pool, slot).unwrap();
    let mut t = Tape {
        words: vec![0; (length >> 32) as usize],
        text: vec![0; length as u32 as usize],
    };
    assert!(k::ses_archive_project(s, pool, slot, &mut t.words, &mut t.text).unwrap());
    t
}

fn view(s: &[u64]) -> [u64; 15] {
    let mut v = [0; 15];
    assert!(k::ses_archive_view(s, &mut v).unwrap());
    v
}

impl Default for AbandonedStore {
    fn default() -> Self {
        let mut d = [0; 2];
        assert!(k::ses_archive_defaults(&mut d).unwrap());
        Self::new(d[0] as usize, d[1])
    }
}
impl AbandonedStore {
    pub(crate) fn new(ram: usize, disk: u64) -> Self {
        let mut s = Vec::new();
        let nonce = getrandom::u64().unwrap_or_default();
        loop {
            let size = k::ses_archive_begin(&mut s, ram as u64, disk, nonce, 1).unwrap();
            if size == 0 {
                break;
            }
            s.resize(size as usize, 0);
        }
        Self {
            pool: Vec::new(),
            borrows: Vec::new(),
            state: Mutex::new(s),
            spill: None,
            #[cfg(test)]
            active_segment: 0,
            #[cfg(test)]
            segments: [SegmentStats { count: 0 }, SegmentStats { count: 0 }],
        }
    }

    pub(crate) fn insert(&mut self, entry: Abandoned) {
        let s = self.state.get_mut().unwrap();
        let (words, bytes) = Tape::measure(&entry);
        let route = k::ses_archive_route(s, words, bytes).unwrap();
        let incoming = if route == 0 {
            Tape::from_entry(&entry, 0)
        } else {
            Tape::header(&entry, true, 0)
        };
        let mut need = [0; 2];
        let slot = loop {
            let id = k::ses_archive_receive(
                s,
                &mut self.pool,
                &incoming.words,
                &incoming.text,
                route,
                &mut need,
            )
            .unwrap();
            if id != 0 {
                break id;
            }
            assert_ne!(need, [0; 2], "invalid archive projection");
            for (buf, size) in [(&mut *s, need[0]), (&mut self.pool, need[1])] {
                if size != 0 {
                    buf.resize(usize::try_from(size).unwrap(), 0);
                }
            }
        };
        if self.borrows.len() < slot as usize {
            self.borrows.resize_with(slot as usize, OnceLock::new);
        }
        let held = &mut self.borrows[slot as usize - 1];
        let previous = held.take();
        if route != 0 {
            held.get_or_init(|| entry);
        }
        let v = view(s);
        if v[5] != 0 {
            let tape = match v[5] {
                0xffffffff => Tape::header(previous.as_ref().unwrap(), false, v[6]),
                0xfffffffe => Tape::from_entry(previous.as_ref().unwrap(), v[6]),
                _ => project(s, &self.pool, 0),
            };
            let limit = v[12].min(u64::from(u32::MAX)) as usize;
            let mut line = vec![0; (tape.text.len() + 512).min(limit)];
            loop {
                let n = k::ses_archive_encode(&tape.words, &tape.text, limit as u64, &mut line)
                    .unwrap();
                if n == -1 {
                    line.resize((line.len() * 2).min(limit), 0);
                    continue;
                }
                line.truncate(usize::try_from(n).unwrap_or_default());
                break;
            }
            let op = k::ses_archive_spill(s, line.len() as u64).unwrap();
            let done = drive(s, self.spill.as_ref(), op, &line);
            if let Some(h) = done.created {
                self.spill = Some(h);
            }
        }
        #[cfg(test)]
        {
            let v = view(s);
            self.active_segment = v[2] as usize;
            self.segments = [SegmentStats { count: v[3] }, SegmentStats { count: v[4] }];
        }
    }
    pub(crate) fn has_ram_ticket(&self, t: Ticket) -> bool {
        k::ses_archive_has_ram_ticket(&self.state.lock().unwrap(), t).unwrap()
    }
    pub(crate) fn get_ram(&self, t: Ticket, g: u64) -> Option<&Abandoned> {
        let s = self.state.lock().unwrap();
        let id = k::ses_archive_get_ram(&s, t, g).unwrap();
        let slot = self.borrows.get(id.checked_sub(1)? as usize)?;
        Some(slot.get_or_init(|| {
            let (capability, why, _) = project(&s, &self.pool, id).unpack();
            Abandoned {
                capability,
                why: why.unwrap(),
            }
        }))
    }
    pub(crate) fn is_evicted_holder(&self, c: &CapabilityInfo) -> bool {
        k::ses_archive_check(
            &self.state.lock().unwrap(),
            c.session,
            c.generation,
            c.owner,
            kind(c),
            c.ticket,
            false,
        )
        .unwrap()
    }
    #[cfg(test)]
    pub(crate) fn is_abandoned_holder(&self, c: &CapabilityInfo) -> bool {
        k::ses_archive_check(
            &self.state.lock().unwrap(),
            c.session,
            c.generation,
            c.owner,
            kind(c),
            c.ticket,
            true,
        )
        .unwrap()
    }
    pub(crate) fn lookup_why(&self, t: Ticket, g: Option<u64>) -> AbandonedLookup {
        let mut s = self.state.lock().unwrap();
        let op = k::ses_archive_lookup(&mut s, t, g.unwrap_or_default(), g.is_some()).unwrap();
        let io = drive(&mut s, self.spill.as_ref(), op, &[]);
        let v = view(&s);
        match v[7] {
            0 => {
                let why = if v[8] != 0 {
                    if k::ses_archive_extent(&s, &self.pool, v[8] as u32).unwrap() == 0 {
                        self.borrows[v[8] as usize - 1].get().unwrap().why.clone()
                    } else {
                        project(&s, &self.pool, v[8] as u32).unpack().1.unwrap()
                    }
                } else {
                    let p = v[10] as usize;
                    let line = &io.segments[v[9] as usize][p..p + v[11] as usize];
                    let mut tape = Tape {
                        words: vec![0; line.len()],
                        text: vec![0; line.len()],
                    };
                    let n = k::ses_archive_decode(
                        line,
                        &mut tape.words,
                        &mut tape.text,
                        &mut vec![0; line.len()],
                    )
                    .unwrap();
                    assert!(n > 0);
                    tape.unpack().1.unwrap()
                };
                AbandonedLookup::Found(Box::new(why))
            }
            1 => AbandonedLookup::Expired(ProvenanceExpired {
                ticket: v[13],
                generation: g.map(|_| v[14]),
                cap_bytes: v[1],
                uncertain: v[8] != 0,
            }),
            2 => AbandonedLookup::SpillUnreadable,
            3 => AbandonedLookup::NotFound,
            _ => unreachable!(),
        }
    }
    pub(crate) fn has_reference(&self, t: Ticket, g: u64) -> bool {
        let mut s = self.state.lock().unwrap();
        let op = k::ses_archive_lookup(&mut s, t, g, true).unwrap();
        drive(&mut s, self.spill.as_ref(), op, &[]);
        k::ses_archive_has_reference(&s).unwrap()
    }
    #[cfg(test)]
    pub(crate) fn ram_len(&self) -> usize {
        k::ses_archive_ram_len(&self.state.lock().unwrap()).unwrap() as usize
    }
    #[cfg(test)]
    pub(crate) fn disk_bytes(&self) -> u64 {
        k::ses_archive_disk_bytes(&self.state.lock().unwrap()).unwrap()
    }
    #[cfg(test)]
    pub(crate) fn expired_count(&self) -> u64 {
        k::ses_archive_expired_count(&self.state.lock().unwrap()).unwrap()
    }

    fn segment_name(i: usize) -> String {
        let mut name = [0; 17];
        assert!(k::ses_archive_name_for(i as u32, &mut name).unwrap());
        String::from_utf8(name.into()).unwrap()
    }
}
impl Drop for AbandonedStore {
    fn drop(&mut self) {
        let s = self.state.get_mut().unwrap_or_else(|e| e.into_inner());
        if let Ok(op) = k::ses_archive_close(s) {
            drive(s, self.spill.as_ref(), op, &[]);
        }
        self.spill.take();
    }
}

#[derive(Default)]
struct Io {
    created: Option<SpillHandle>,
    segments: [Vec<u8>; 2],
}

fn drive(s: &mut [u64], existing: Option<&SpillHandle>, mut op: u32, line: &[u8]) -> Io {
    let mut io = Io::default();
    let mut path = PathBuf::new();
    let mut fd: Option<File> = None;
    while op != 0 {
        let mut r = [0; 7];
        assert!(k::ses_archive_poll(s, &mut r).unwrap());
        assert_eq!(r[3], u64::from(op));
        let index = r[4] as usize;
        let dir = existing.or(io.created.as_ref());
        let mut count = 0;
        let mut rows = Vec::new();
        let mut status = 0;
        match op {
            1 => {
                let mut name = [0; 48];
                let (Ok(a), Ok(b)) = (getrandom::u64(), getrandom::u64()) else {
                    op = k::ses_archive_ack(s, &r, 1, 0, &[]).unwrap();
                    continue;
                };
                assert!(k::ses_archive_directory(a, b, &mut name).unwrap());
                path = std::env::temp_dir().join(std::str::from_utf8(&name).unwrap());
                if let Err(e) = DirBuilder::new().mode(0o700).create(&path) {
                    status = if e.kind() == std::io::ErrorKind::AlreadyExists {
                        2
                    } else {
                        1
                    };
                }
            }
            2 => {
                let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
                match openat(rustix::fs::CWD, &path, flags, Mode::empty()) {
                    Ok(d) => {
                        io.created = Some(SpillHandle {
                            path: path.clone(),
                            dir_fd: File::from(d),
                        })
                    }
                    Err(_) => status = 1,
                }
            }
            3 => status = u32::from(fs::remove_dir(&path).is_err()),
            4 | 14 => {
                let name = AbandonedStore::segment_name(index);
                status = match unlinkat(&dir.unwrap().dir_fd, name, AtFlags::empty()) {
                    Ok(()) => 0,
                    Err(Errno::NOENT) => 2,
                    Err(_) => 1,
                };
            }
            5 | 10 => {
                let name = AbandonedStore::segment_name(index);
                let (access, mode) = if op == 5 {
                    (
                        OFlags::WRONLY | OFlags::CREATE | OFlags::APPEND,
                        Mode::from_bits_truncate(0o600),
                    )
                } else {
                    (OFlags::RDONLY, Mode::empty())
                };
                let flags = access | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK;
                match openat(&dir.unwrap().dir_fd, name, flags, mode) {
                    Ok(file) => fd = Some(File::from(file)),
                    Err(_) => status = 1,
                }
            }
            6 | 11 => match fstat(fd.as_ref().unwrap()) {
                Ok(st) => {
                    status =
                        u32::from(FileType::from_raw_mode(st.st_mode) != FileType::RegularFile);
                    count = st.st_size as u64;
                }
                Err(_) => status = 1,
            },
            7 => match fd.as_mut().unwrap().write_all(line) {
                Ok(()) => count = line.len() as u64,
                Err(_) => status = 1,
            },
            8 => status = u32::from(fd.as_mut().unwrap().set_len(r[6]).is_err()),
            9 | 13 => drop(fd.take()),
            12 => {
                let data = &mut io.segments[index];
                match fd.as_ref().unwrap().take(r[6]).read_to_end(data) {
                    Ok(n) => {
                        count = n as u64;
                        rows.resize(view(s)[3 + index] as usize * 5, 0);
                        let mut size = 512;
                        loop {
                            let rc = k::ses_archive_segment(
                                data,
                                &mut rows,
                                &mut vec![0; size],
                                &mut vec![0; size],
                                &mut vec![0; size],
                            )
                            .unwrap();
                            if rc == -1 {
                                size *= 2;
                                continue;
                            }
                            status = u32::from(rc < 0);
                            break;
                        }
                    }
                    Err(_) => status = 1,
                }
            }
            15 => {} // The caller releases its owning Option on return.
            16 => status = u32::from(fs::remove_dir(&dir.unwrap().path).is_err()),
            _ => unreachable!("unknown archive request {op}"),
        }
        op = k::ses_archive_ack(s, &r, status, count, &rows).unwrap();
    }
    io
}

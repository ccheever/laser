use crate::api::{self, ProvenanceExpired};
use archive_ffi as k;
use exact_engine_api::{CapabilityInfo, Kind, Recovery, Ticket};
use rustix::{
    fs::{fstat, openat, unlinkat, AtFlags, FileType, Mode, OFlags},
    io::Errno,
};
use std::{
    ffi::OsStr,
    fs::{self, DirBuilder, File},
    io::{Read, Write},
    ops::{Deref, DerefMut},
    os::unix::fs::DirBuilderExt,
    os::unix::{ffi::OsStrExt, io::AsRawFd},
    path::{Path, PathBuf},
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

// The OS descriptor stays here. K binds and releases its token and
// stores the path bytes in this loan. The original tests use path.join.
struct Directory {
    path: DirectoryPath,
    dir_fd: File,
}
struct DirectoryPath(Vec<u8>);
impl Deref for DirectoryPath {
    type Target = Path;
    fn deref(&self) -> &Path {
        Path::new(OsStr::from_bytes(&self.0))
    }
}
fn token(fd: &File) -> u32 {
    fd.as_raw_fd() as u32 + 1
}

#[derive(Default)]
struct Resident {
    words: Vec<u64>,
    cells: Vec<k::SesArchiveBorrow>,
    directory: k::SesSpillHandle,
}
impl Deref for Resident {
    type Target = [u64];
    fn deref(&self) -> &Self::Target {
        &self.words
    }
}
impl DerefMut for Resident {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.words
    }
}

// The returned reference must remain valid after unlocking. No inserted
// Abandoned is retained. The projection is made only for get_ram.
#[derive(Default)]
struct Loans {
    generation: u64,
    reference: OnceLock<Abandoned>,
    pages: Option<Pages>,
}

#[derive(Default)]
struct Pages {
    item: k::SesArchivePages,
    buffers: Vec<Tape>,
}

impl Pages {
    fn page(&self, channel: u32, at: u64) -> k::SesArchivePage {
        let row = k::ses_archive_page(&self.item, channel, at).unwrap();
        assert_ne!(row.page, 0);
        row
    }
    fn capture(entry: &Abandoned, value: k::SesAbandoned, words: u64, bytes: u64) -> Self {
        let mut pages = Pages::default();
        assert!(k::ses_archive_plan(value, words, bytes, &mut pages.item).unwrap());
        pages
            .buffers
            .resize_with(pages.item.count as usize, Tape::default);
        let mut writer = Writer {
            pages: &mut pages,
            pos: [0; 2],
            current: Default::default(),
        };
        Tape::write_entry(entry, 0, &mut writer);
        assert_eq!(writer.pos, [words, bytes]);
        pages
    }
    fn project(&self) -> Tape {
        let mut t = Tape::default();
        for channel in 0..=1 {
            let len = if channel == 0 {
                self.item.words
            } else {
                self.item.bytes
            };
            let mut at = 0;
            while at < len {
                let row = self.page(channel, at);
                let block = &self.buffers[row.page as usize - 1];
                t.words.extend_from_slice(&block.words);
                t.text.extend_from_slice(&block.text);
                at += u64::from(row.size);
            }
        }
        t
    }
    fn spill(&self, entry: k::SesAbandoned) -> Tape {
        if entry.requested == 0xffffffff {
            let row = self.page(0, 0);
            let mut words = vec![0; 8];
            let n = k::ses_archive_compact(
                entry,
                &self.buffers[row.page as usize - 1].words,
                &mut words,
            )
            .unwrap();
            assert_ne!(n, 0);
            words.truncate(n as usize);
            Tape {
                words,
                text: Vec::new(),
            }
        } else {
            let mut t = self.project();
            *t.words.last_mut().unwrap() = entry.sequence;
            t
        }
    }
}

// Transcribe directly into the backing pages selected by K. No wide
// source is flattened into a single ABI slice, even during admission.
struct Writer<'a> {
    pages: &'a mut Pages,
    pos: [u64; 2],
    current: [k::SesArchivePage; 2],
}
impl Writer<'_> {
    fn loan(&mut self, channel: usize, len: usize) -> (&mut Tape, usize) {
        let at = self.pos[channel];
        let row = &mut self.current[channel];
        if at == row.first + u64::from(row.size) {
            *row = self.pages.page(channel as u32, at);
        }
        let count = len.min((row.first + u64::from(row.size) - at) as usize);
        self.pos[channel] += count as u64;
        (&mut self.pages.buffers[row.page as usize - 1], count)
    }
}
impl values::Sink for Writer<'_> {
    fn word(&mut self, value: u64) {
        self.loan(0, 1).0.words.push(value);
    }
    fn bytes(&mut self, mut value: &[u8]) {
        while !value.is_empty() {
            let (page, n) = self.loan(1, value.len());
            page.text.extend_from_slice(&value[..n]);
            value = &value[n..];
        }
    }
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
    state: Mutex<Resident>,
    pool: Vec<u64>,
    loans: Vec<Loans>,
    spill: Option<Directory>,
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
            loans: Vec::new(),
            state: Mutex::new(Resident {
                words: s,
                ..Default::default()
            }),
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
            for (buf, size) in [(&mut s.words, need[0]), (&mut self.pool, need[1])] {
                if size != 0 {
                    buf.resize(usize::try_from(size).unwrap(), 0);
                }
            }
        };
        let index = slot as usize - 1;
        if self.loans.len() <= index {
            self.loans.resize_with(index + 1, Default::default);
            s.cells.resize(index + 1, Default::default());
        }
        let cell = &mut s.cells[index];
        let mut displaced = k::SesAbandoned::default();
        let generation = k::ses_archive_assign(&s.words, slot, cell, &mut displaced).unwrap();
        assert_ne!(generation, 0);
        let pages = (route != 0).then(|| Pages::capture(&entry, cell.entry, words, bytes));
        let previous = std::mem::replace(
            &mut self.loans[index],
            Loans {
                generation,
                pages,
                reference: OnceLock::new(),
            },
        );
        let v = view(s);
        if v[5] != 0 {
            let tape = match displaced.requested {
                0xffffffff | 0xfffffffe => previous.pages.as_ref().unwrap().spill(displaced),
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
        let (loan, payload) = self.resolve(&s, id)?;
        Some(loan.reference.get_or_init(|| {
            let (capability, why, _) = self.project_ram(&s, id, loan, payload).unpack();
            Abandoned {
                capability,
                why: why.unwrap(),
            }
        }))
    }
    fn resolve(&self, s: &Resident, id: u32) -> Option<(&Loans, u32)> {
        let index = id.checked_sub(1)? as usize;
        let loan = self.loans.get(index)?;
        let payload = k::ses_archive_access(s, id, &s.cells[index], loan.generation).unwrap();
        (payload != 0).then_some((loan, payload))
    }
    fn project_ram(&self, s: &Resident, id: u32, loan: &Loans, payload: u32) -> Tape {
        match payload {
            0xffffffff | 0xfffffffe => loan.pages.as_ref().unwrap().project(),
            _ => project(s, &self.pool, id),
        }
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
                    let id = v[8] as u32;
                    let (loan, payload) = self.resolve(&s, id).unwrap();
                    self.project_ram(&s, id, loan, payload).unpack().1.unwrap()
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
        for (cell, loan) in s.cells.iter_mut().zip(&self.loans) {
            if !std::thread::panicking() {
                assert!(k::ses_archive_unpublish(cell, loan.generation).unwrap());
            }
        }
        self.spill.take();
    }
}

#[derive(Default)]
struct Io {
    created: Option<Directory>,
    segments: [Vec<u8>; 2],
}

// Keep each ABI transfer within u32. K selects the last complete
// record and returns absolute byte offsets for the published rows.
pub(super) fn grow(size: usize) -> usize {
    size.saturating_mul(2).min(u32::MAX as usize)
}

fn read_rows(data: &[u8], rows: &mut [u64]) -> bool {
    const WINDOW: usize = 65536;
    let mut at = 0;
    let mut written = 0;
    let mut width = WINDOW;
    let mut words = vec![0; 512];
    let mut text = vec![0; 512];
    let mut scratch = vec![0; 512];
    loop {
        let n = width.min(data.len() - at);
        let mut used = [n as u32];
        let rc = if data.len() <= WINDOW {
            k::ses_archive_segment(data, rows, &mut words, &mut text, &mut scratch)
        } else {
            k::ses_archive_window(
                &data[at..at + n],
                at as u64,
                at + n == data.len(),
                &mut rows[written..],
                &mut words,
                &mut text,
                &mut scratch,
                &mut used,
            )
        }
        .unwrap();
        match rc {
            -3 if width < u32::MAX as usize => width = grow(width),
            -1 if words.len() < u32::MAX as usize => {
                let size = grow(words.len());
                words.resize(size, 0);
                text.resize(size, 0);
                scratch.resize(size, 0);
            }
            x if x >= 0 => {
                written += x as usize;
                at += used[0] as usize;
                if at == data.len() {
                    return written == rows.len();
                }
                if used[0] == 0 {
                    return false;
                }
                width = WINDOW;
            }
            _ => return false,
        }
    }
}

fn drive(s: &mut Resident, existing: Option<&Directory>, mut op: u32, line: &[u8]) -> Io {
    let mut io = Io::default();
    let mut path = PathBuf::new();
    let mut fd: Option<File> = None;
    while op != 0 {
        let mut r = [0; 7];
        assert!(k::ses_archive_poll(s, &mut r).unwrap());
        assert_eq!(r[3], u64::from(op));
        let index = r[4] as usize;
        let dir = existing.or(io.created.as_ref());
        if matches!(op, 4 | 5 | 10 | 14 | 15 | 16) {
            let selected = k::ses_archive_directory_token(&mut s.directory, &r).unwrap();
            assert_eq!(selected, token(&dir.unwrap().dir_fd));
        }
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
                        let dir_fd = File::from(d);
                        let name = path.as_os_str().as_bytes();
                        let mut backing = vec![0; name.len()];
                        assert!(k::ses_archive_bind(
                            &mut s.directory,
                            &r,
                            token(&dir_fd),
                            name,
                            &mut backing
                        )
                        .unwrap());
                        io.created = Some(Directory {
                            path: DirectoryPath(backing),
                            dir_fd,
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
                        let expected = view(s)[3 + index] as usize;
                        if expected > u32::MAX as usize / 5 {
                            status = 1;
                        } else {
                            rows.resize(expected * 5, 0);
                            status = u32::from(!read_rows(data, &mut rows));
                        }
                    }
                    Err(_) => status = 1,
                }
            }
            15 => {} // The caller releases its owning Option on return.
            16 => status = u32::from(fs::remove_dir(&*dir.unwrap().path).is_err()),
            _ => unreachable!("unknown archive request {op}"),
        }
        op = k::ses_archive_ack(s, &r, status, count, &rows).unwrap();
    }
    io
}

use crate::bridge::library as k;
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
use std::{
    fs,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

pub enum SourceTarget {
    Web,
    Macos,
}

// A loan of bytes to the K map. The first two words are the
// published row and byte counts. No map operation runs in Rust.
struct Loan {
    words: Vec<u64>,
    names: Vec<u8>,
}
impl Default for Loan {
    fn default() -> Self {
        Self {
            words: vec![0; 2],
            names: Vec::new(),
        }
    }
}
impl Loan {
    fn put(&mut self, target: u32, path: &[u8], raw: &[u8], meta: &[u64]) {
        loop {
            match k::xcli_watch_record(target, path, raw, meta, &mut self.words, &mut self.names)
                .unwrap()
            {
                -1 => self.words.resize(self.words.len() * 2 + 8, 0),
                -2 => self
                    .names
                    .resize(self.names.len() * 2 + path.len() + raw.len() + 4, 0),
                n if n >= 0 => break,
                _ => unreachable!(),
            }
        }
    }
    fn probe(&mut self, i: u32, update: bool) -> bool {
        let span = k::xcli_watch_spelling(i, &self.words, &self.names).unwrap();
        let a = span as u32 as usize;
        let bytes = &self.names[a..a + (span >> 32) as usize];
        #[cfg(unix)]
        let path = Path::new(std::ffi::OsStr::from_bytes(bytes));
        #[cfg(not(unix))]
        let path = Path::new(std::str::from_utf8(bytes).unwrap());
        let meta = facts(fs::metadata(path).ok());
        k::xcli_watch_probe(i, update, &meta, &mut self.words).unwrap() == 1
    }
}

fn key(path: &Path) -> Vec<u8> {
    let raw = path.as_os_str().as_encoded_bytes();
    let mut d = vec![0; raw.len()];
    let n = k::xcli_watch_path(raw, &mut d).unwrap();
    d.truncate(n.try_into().unwrap());
    d
}

fn facts(meta: Option<fs::Metadata>) -> [u64; 6] {
    let Some(m) = meta else { return [0; 6] };
    #[cfg(unix)]
    let inode = std::os::unix::fs::MetadataExt::ino(&m);
    #[cfg(not(unix))]
    let inode = 0;
    let mut r = [
        if m.is_dir() {
            2
        } else if m.is_file() {
            1
        } else {
            3
        },
        m.len(),
        inode,
        0,
        0,
        0,
    ];
    if let Ok(t) = m.modified() {
        let (tag, d) = match t.duration_since(UNIX_EPOCH) {
            Ok(d) => (1, d),
            Err(e) => (2, e.duration()),
        };
        r[3] = tag;
        r[4] = d.as_secs();
        r[5] = d.subsec_nanos().into();
    }
    r
}

#[derive(Default)]
pub struct InputWatch {
    root: PathBuf,
    surface: PathBuf,
    locale: PathBuf,
    files: Loan,
    edges: Loan,
    native: Loan,
    seen: [u64; 7],
}

impl InputWatch {
    pub fn new(app: &Path) -> Self {
        let mut w = Self {
            root: app.to_owned(),
            ..Self::default()
        };
        w.drive(0, |_| {});
        w
    }
    pub fn watch_macos(&mut self) {
        self.drive(1, |_| {});
    }
    pub fn observe(&mut self, target: SourceTarget, paths: Vec<PathBuf>, complete: bool) {
        let target = match target {
            SourceTarget::Web => 1,
            SourceTarget::Macos => 2,
        };
        let surface = key(&self.surface);
        assert!(k::xcli_observe(target, complete, &mut self.edges.words).unwrap());
        for path in paths {
            let bytes = key(&path);
            if k::xcli_watch_keep(
                path.is_absolute(),
                &bytes,
                &surface,
                &self.files.words,
                &self.files.names,
            )
            .unwrap()
            {
                self.edges
                    .put(target, &bytes, path.as_os_str().as_encoded_bytes(), &[]);
            }
        }
        let mut fresh = Loan {
            words: vec![0; self.edges.words.len()],
            names: vec![0; self.edges.names.len()],
        };
        assert!(k::xcli_watch_retire(
            &self.edges.words,
            &self.edges.names,
            &mut fresh.words,
            &mut fresh.names
        )
        .unwrap());
        self.edges = fresh;
    }
    pub fn rebuild(&mut self, manual: bool, build: impl FnMut(&mut Self)) {
        self.drive(2 + u32::from(manual), build);
    }
    fn drive(&mut self, task: u32, mut build: impl FnMut(&mut Self)) {
        let mut frame = [0; 5];
        let mut canonical = None;
        let mut opened: Vec<fs::ReadDir> = vec![];
        let mut entry: Option<fs::DirEntry> = None;
        let mut dir = PathBuf::new();
        let mut mac = std::collections::BTreeSet::<PathBuf>::new().into_iter();
        let mut files = Loan::default();
        let mut meta = [0; 6];
        let mut name = std::ffi::OsString::new();
        let (mut op, mut kind, mut ok) = (0, 0, true);
        loop {
            op = k::xcli_watch(
                task,
                op,
                kind,
                self.edges.words[0] as u32,
                self.native.words[0] as u32,
                ok,
                name.as_encoded_bytes(),
                &meta,
                &mut frame,
                &mut self.seen,
            )
            .unwrap();
            ok = true;
            kind = 0;
            match op {
                1 => {
                    canonical = self.root.canonicalize().ok();
                    ok = canonical.is_some();
                }
                2 | 3 => {
                    if op == 2 {
                        self.root = canonical.take().unwrap();
                    }
                    let mut buf = [0; 128];
                    let n = k::cli_surface_newer_rust(&mut buf).unwrap() as usize;
                    self.surface = self.root.join(std::str::from_utf8(&buf[..n]).unwrap());
                    let n = k::xcli_watch_locale(&mut buf).unwrap() as usize;
                    self.locale = self.root.join(std::str::from_utf8(&buf[..n]).unwrap());
                }
                4 => match fs::read_dir(&dir) {
                    Ok(r) => opened.push(r),
                    Err(_) => ok = false,
                },
                5 => match opened.last_mut().unwrap().next() {
                    Some(Ok(e)) => {
                        kind = 1;
                        name = e.file_name();
                        entry = Some(e);
                    }
                    Some(Err(_)) => {}
                    None => kind = 2,
                },
                6 => {
                    let e = entry.as_ref().unwrap();
                    meta = facts(e.metadata().ok());
                    kind = meta[0] as u32;
                    dir = e.path();
                }
                7 => files.put(0, &key(&dir), dir.as_os_str().as_encoded_bytes(), &meta),
                8 => {
                    opened.pop().unwrap();
                }
                9 => {
                    ok = k::xcli_watch_equal(
                        &files.words,
                        &self.files.words,
                        &files.names,
                        &self.files.names,
                    )
                    .unwrap()
                }
                10 => ok = self.edges.probe(frame[2], true),
                11 => meta = facts(fs::metadata(&self.surface).ok()),
                12 => ok = self.locale.is_dir(),
                13 => ok = self.native.probe(frame[2], false),
                14 => {
                    mac = exact_macos::calls::watch_inputs(&self.root).into_iter();
                    self.native = Loan::default();
                }
                15 => match mac.next() {
                    Some(path) => self.native.put(
                        0,
                        &key(&path),
                        path.as_os_str().as_encoded_bytes(),
                        &facts(fs::metadata(&path).ok()),
                    ),
                    None => ok = false,
                },
                16 => std::mem::swap(&mut self.files, &mut files),
                17 => build(self),
                18 => {
                    dir = self.root.clone();
                    files.words[..2].fill(0);
                }
                19 => return,
                _ => unreachable!(),
            }
        }
    }
}

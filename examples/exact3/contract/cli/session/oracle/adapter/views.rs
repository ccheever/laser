use session_bindings::ffi as k;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

fn view(bytes: &[u8], span: k::CliRange) -> &[u8] {
    &bytes[span.start as usize..span.end as usize]
}

#[derive(Default)]
struct Overlays {
    store: k::CliStore,
    rows: Vec<k::CliRange>,
    bytes: Vec<u8>,
}

impl Overlays {
    fn clear(&mut self) {
        assert!(k::cli_overlay_clear(&mut self.store).unwrap());
    }
    fn put(&mut self, raw: &Path, key: &Path, text: &str) {
        loop {
            let r = k::cli_overlay_put(
                &mut self.store,
                &mut self.rows,
                &mut self.bytes,
                raw.as_os_str().as_bytes(),
                key.as_os_str().as_bytes(),
                text.as_bytes(),
            )
            .unwrap();
            match r.status {
                0 => return,
                2 => {
                    self.rows.resize(r.value as usize, Default::default());
                    self.bytes.resize(r.remaining as usize, 0);
                }
                _ => panic!("invalid overlay result {r:?}"),
            }
        }
    }
    fn get(&self, raw: &Path, key: &Path) -> Option<&str> {
        let span = k::cli_overlay_get(
            &self.store,
            &self.rows,
            &self.bytes,
            raw.as_os_str().as_bytes(),
            key.as_os_str().as_bytes(),
        )
        .unwrap();
        (span.start != u32::MAX).then(|| std::str::from_utf8(view(&self.bytes, span)).unwrap())
    }
    fn snapshot(&self) -> Self {
        let mut rows = vec![k::CliRange::default(); self.store.rows as usize];
        let mut bytes = vec![0; self.store.bytes as usize];
        let store =
            k::cli_overlay_snapshot(&self.store, &self.rows, &self.bytes, &mut rows, &mut bytes)
                .unwrap();
        Self { store, rows, bytes }
    }
    // Conversion for the independent resolver and edits APIs.
    fn pairs(&self) -> impl Iterator<Item = (PathBuf, Arc<str>)> + '_ {
        self.rows[..self.store.rows as usize]
            .chunks_exact(2)
            .map(|pair| {
                let key = PathBuf::from(OsStr::from_bytes(view(&self.bytes, pair[0])));
                let text = std::str::from_utf8(view(&self.bytes, pair[1])).unwrap();
                (key, Arc::from(text))
            })
    }
}

#[derive(Default)]
pub(crate) struct Observations {
    pub(crate) store: k::CliStore,
    ids: Vec<u32>,
    ends: Vec<u32>,
    bytes: Vec<u8>,
}
impl Observations {
    fn begin(&mut self) -> k::CliRange {
        let frame = k::cli_watch_begin(&mut self.store).unwrap();
        assert_ne!(frame.start, u32::MAX);
        frame
    }
    pub(crate) fn record(&mut self, path: &Path) {
        loop {
            let r = k::cli_watch_append(
                &mut self.store,
                &mut self.ids,
                &mut self.ends,
                &mut self.bytes,
                path.as_os_str().as_bytes(),
            )
            .unwrap();
            match r.status {
                0 => return,
                2 => {
                    self.ids.resize(r.value as usize, 0);
                    self.ends.resize(r.value as usize, 0);
                    self.bytes.resize(r.remaining as usize, 0);
                }
                _ => panic!("invalid observation {r:?}"),
            }
        }
    }
    pub(crate) fn ordered(&self) -> Vec<PathBuf> {
        self.ends
            .windows(2)
            .take(self.store.rows as usize)
            .map(|span| {
                PathBuf::from(OsStr::from_bytes(
                    &self.bytes[span[0] as usize..span[1] as usize],
                ))
            })
            .collect()
    }
    fn finish(&mut self, frame: k::CliRange) -> Vec<PathBuf> {
        let end = k::cli_watch_end(
            &mut self.store,
            frame,
            &mut self.ids,
            &self.ends,
            &self.bytes,
        )
        .unwrap();
        self.ids[frame.start as usize..end as usize]
            .iter()
            .map(|&i| {
                let index = i as usize;
                let range = self.ends[index] as usize..self.ends[index + 1] as usize;
                PathBuf::from(OsStr::from_bytes(&self.bytes[range]))
            })
            .collect()
    }
}
pub(crate) fn lookup<'a>(
    map: &'a BTreeMap<PathBuf, Arc<str>>,
    raw: &Path,
    canonical: &Path,
) -> Option<&'a str> {
    let mut names = Vec::new();
    let mut ends = Vec::with_capacity(map.len() + 1);
    ends.push(0);
    for key in map.keys() {
        names.extend_from_slice(key.as_os_str().as_bytes());
        ends.push(u32::try_from(names.len()).unwrap());
    }
    let which = k::cli_cx_loan_index(
        &ends,
        &names,
        raw.as_os_str().as_bytes(),
        canonical.as_os_str().as_bytes(),
    )
    .unwrap();
    map.values().nth(which as usize).map(Arc::as_ref)
}

fn replace_view(session: &mut k::CliCompileSession, ends: &[u32], blob: &[u8]) -> Overlays {
    let mut fresh = Overlays::default();
    loop {
        let r = k::cli_cx_replace(
            session,
            ends,
            blob,
            &mut fresh.store,
            &mut fresh.rows,
            &mut fresh.bytes,
        )
        .unwrap();
        match r.status {
            0 => {
                assert_eq!(r.progress as usize, (ends.len() - 1) / 3);
                return fresh;
            }
            2 => {
                if fresh.rows.len() < r.value as usize {
                    fresh.rows.resize(
                        (r.value as usize).max(fresh.rows.len() * 2),
                        Default::default(),
                    );
                }
                if fresh.bytes.len() < r.remaining as usize {
                    fresh
                        .bytes
                        .resize((r.remaining as usize).max(fresh.bytes.len() * 2), 0);
                }
            }
            _ => panic!("invalid replacement {r:?}"),
        }
    }
}

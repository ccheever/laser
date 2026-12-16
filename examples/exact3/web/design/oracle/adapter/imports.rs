// Ordinary maps use one K owner. Oversized maps retain a host directory
// of paged K results to lend stable strings from Design::source_at.
use design_imports::host::Session as ImportSession;
use std::os::unix::ffi::OsStrExt;

struct Imports {
    session: std::cell::RefCell<ImportSession>,
    bytes: Vec<u8>,
    pages: Option<BTreeMap<PathBuf, String>>,
    limit: usize,
}

impl Default for Imports {
    fn default() -> Self {
        let mut session = ImportSession::new(1).unwrap();
        session.create(0).unwrap();
        Self {
            session: session.into(),
            bytes: Vec::new(),
            pages: None,
            limit: 1 << 28,
        }
    }
}

impl Imports {
    fn put(&mut self, entry: Option<&Path>, path: &Path, value: &str) -> i64 {
        let key = path.as_os_str().as_bytes();
        if self.pages.is_some()
            || self.bytes.len() + key.len() + value.len() > self.limit
            || entry.is_some_and(|p| p.as_os_str().len() > self.limit)
        {
            if entry == Some(path) {
                return -2;
            }
            if self.pages.is_none() {
                self.pages = Some(
                    self.iter()
                        .map(|(k, v)| (k.to_owned(), v.to_owned()))
                        .collect(),
                );
                self.bytes = Vec::new();
            }
            let pages = self.pages.as_mut().unwrap();
            if entry.is_some() && !pages.contains_key(path) {
                return -4;
            }
            let mut name = Vec::with_capacity(key.len());
            let mut text = String::with_capacity(value.len());
            // The native owner packs each borrowed piece. Path identity
            // across piece boundaries follows the host's Unix Path API.
            for bytes in key.chunks(self.limit) {
                let mut page = Self::default();
                let part = Path::new(std::ffi::OsStr::from_bytes(bytes));
                assert!(page.put(None, part, "") >= 0);
                name.extend_from_slice(page.item(0).0.as_os_str().as_bytes());
            }
            let mut rest = value;
            while !rest.is_empty() {
                let n = rest.floor_char_boundary(self.limit.min(rest.len()));
                let mut page = Self::default();
                assert!(page.put(None, Path::new(""), &rest[..n]) >= 0);
                text.push_str(page.item(0).1);
                rest = &rest[n..];
            }
            if entry.is_none() {
                pages.remove(path);
            }
            pages.insert(
                Path::new(std::ffi::OsStr::from_bytes(&name)).to_owned(),
                text,
            );
            return pages.len() as i64;
        }
        let old = self.bytes.len();
        self.bytes.resize(old + key.len() + value.len(), 0);
        let n = self
            .session
            .get_mut()
            .put(
                0,
                entry.map_or(&[], |p| p.as_os_str().as_bytes()),
                key,
                value.as_bytes(),
                entry.is_some(),
                &mut self.bytes,
            )
            .unwrap();
        self.bytes.truncate(usize::try_from(n).unwrap_or(old));
        n
    }

    fn item(&self, slot: u32) -> (&Path, &str) {
        let mut span = [0; 3];
        assert!(self.session.borrow_mut().row(0, slot, &mut span).unwrap());
        let [start, body, end] = span.map(|n| n as usize);
        (
            Path::new(std::ffi::OsStr::from_bytes(&self.bytes[start..body])),
            std::str::from_utf8(&self.bytes[body..end]).unwrap(),
        )
    }

    fn source<'a>(&'a self, entry: &Path, source: &'a str, path: &Path) -> Option<&'a str> {
        if self.pages.is_some()
            || entry.as_os_str().len() > self.limit
            || path.as_os_str().len() > self.limit
        {
            if path == entry {
                return Some(source);
            }
            if let Some(rows) = &self.pages {
                return rows.get(path).map(String::as_str);
            }
            return self.iter().find(|(p, _)| *p == path).map(|(_, s)| s);
        }
        let slot = self
            .session
            .borrow_mut()
            .find(
                0,
                &self.bytes,
                entry.as_os_str().as_bytes(),
                path.as_os_str().as_bytes(),
            )
            .unwrap();
        match slot {
            -2 => Some(source),
            -1 => None,
            n => Some(self.item(u32::try_from(n).unwrap()).1),
        }
    }

    fn iter(&self) -> impl Iterator<Item = (&Path, &str)> {
        let n = self.session.borrow_mut().count(0).unwrap();
        (0..if self.pages.is_none() { n } else { 0 })
            .map(|i| self.item(i))
            .chain(
                self.pages
                    .iter()
                    .flat_map(|rows| rows.iter().map(|(k, v)| (k.as_path(), v.as_str()))),
            )
    }
}

impl<P: AsRef<Path>, S: AsRef<str>> FromIterator<(P, S)> for Imports {
    fn from_iter<I: IntoIterator<Item = (P, S)>>(items: I) -> Self {
        let mut map = Self::default();
        for (name, value) in items {
            assert!(map.put(None, name.as_ref(), value.as_ref()) >= 0);
        }
        map
    }
}

impl Clone for Imports {
    fn clone(&self) -> Self {
        self.iter().collect()
    }
}

fn overlays(app: &Path, source: &str, imported: &Imports) -> Vec<(PathBuf, String)> {
    std::iter::once((app.join("app.contract"), source.to_owned()))
        .chain(
            imported
                .iter()
                .map(|(p, text)| (p.to_owned(), text.to_owned())),
        )
        .collect()
}

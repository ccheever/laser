// The owner stores all rows. The caller holds one contiguous byte loan
// because Design::source_at returns a string borrowed from &self.
use design_imports::host::Session as ImportSession;
use std::os::unix::ffi::OsStrExt;

struct Imports {
    session: std::cell::RefCell<ImportSession>,
    bytes: Vec<u8>,
}

impl Default for Imports {
    fn default() -> Self {
        let mut session = ImportSession::new(1).unwrap();
        session.create(0).unwrap();
        Self {
            session: session.into(),
            bytes: Vec::new(),
        }
    }
}

impl Imports {
    fn put(&mut self, entry: Option<&Path>, path: &Path, value: &str) -> i64 {
        let key = path.as_os_str().as_bytes();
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
        (0..n).map(|i| self.item(i))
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

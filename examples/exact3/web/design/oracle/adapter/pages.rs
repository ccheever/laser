// Page directory for script loans larger than a single native address
// space. A directory entry owns a sequence of independent K tables.
// Normal profiles share a single table until a loan would exceed its budget.
type ScriptDirectory = std::collections::BTreeMap<String, ScriptPages>;
type Decisions = std::collections::BTreeMap<String, bool>;

#[derive(Clone)]
struct ScriptPages {
    chunks: Vec<FlatScripts>,
    lengths: [usize; 6],
}
impl ScriptPages {
    fn new(file: &str, parts: [&str; 5], keys: Option<bool>, limit: usize) -> Self {
        let limit = limit.min(1 << 20);
        let mut chunks = Vec::new();
        let mut lengths = [0; 6];
        for (i, mut text) in std::iter::once(file).chain(parts).enumerate() {
            lengths[i] = text.len();
            loop {
                let n = text.floor_char_boundary(limit.min(text.len()));
                let mut page = FlatScripts::default();
                page.route("", [&text[..n], "", "", "", ""], keys);
                chunks.push(page);
                text = &text[n..];
                if text.is_empty() {
                    break;
                }
            }
        }
        Self { chunks, lengths }
    }
    fn matches(&self, other: &Self) -> bool {
        self.lengths == other.lengths
            && self.chunks.len() == other.chunks.len()
            && self
                .chunks
                .iter()
                .zip(&other.chunks)
                .all(|(a, b)| a.matches(b))
    }
    fn bytes(&self) -> usize {
        self.chunks.iter().map(|c| c.work().1).sum::<usize>() - self.lengths[0]
    }
}

fn unpack(data: &[u8], fields: &[u32], emit: &mut impl FnMut(&str, [&str; 5], Option<bool>)) {
    let mut pos = 0;
    let mut field = |i: usize| {
        let at = pos;
        pos += fields[i] as usize;
        std::str::from_utf8(&data[at..pos]).unwrap()
    };
    let name = field(0);
    emit(
        name,
        std::array::from_fn(|i| field(i + 1)),
        match fields[6] {
            0 => None,
            1 => Some(false),
            2 => Some(true),
            _ => unreachable!(),
        },
    );
}

#[derive(Clone, Default)]
pub(crate) struct ScriptSet {
    flat: FlatScripts,
    pages: Option<ScriptDirectory>,
    used: usize,
}
impl ScriptSet {
    fn directory(&self, limit: usize) -> ScriptDirectory {
        if let Some(p) = &self.pages {
            return p.clone();
        }
        let mut rows = ScriptDirectory::new();
        self.flat.visit(|name, parts, key| {
            rows.insert(name.to_owned(), ScriptPages::new(name, parts, key, limit));
        });
        rows
    }
    fn insert(
        &mut self,
        file: &str,
        parts: [&str; 5],
        keys: Option<bool>,
        charge: usize,
        limit: usize,
    ) {
        if self.pages.is_none() && charge <= limit - self.used {
            self.flat.route(file, parts, keys);
            self.used += charge;
            return;
        }
        if self.pages.is_none() {
            self.pages = Some(self.directory(limit));
            self.flat = FlatScripts::default();
        }
        self.pages
            .as_mut()
            .unwrap()
            .insert(file.to_owned(), ScriptPages::new(file, parts, keys, limit));
    }
    fn compare(&self, b: &Self, limit: usize) -> bool {
        if self.pages.is_none() && b.pages.is_none() {
            return self.flat.matches(&b.flat);
        }
        let a = self.directory(limit);
        let b = b.directory(limit);
        a.len() == b.len()
            && a.iter()
                .all(|(k, v)| b.get(k).is_some_and(|w| v.matches(w)))
    }
}

#[derive(Clone)]
pub(crate) enum EditScripts {
    Store(Arc<ScriptSet>),
    Compare {
        installed: Arc<ScriptSet>,
        flat: FlatScripts,
        used: usize,
        pages: Option<(Arc<ScriptDirectory>, Decisions, usize)>,
    },
}
impl Default for EditScripts {
    fn default() -> Self {
        Self::Store(Arc::default())
    }
}
impl EditScripts {
    pub fn route(&mut self, file: &str, parts: [&str; 5], keys: Option<bool>) {
        self.route_with_limit(file, parts, keys, 1 << 30)
    }
    fn route_with_limit(&mut self, file: &str, parts: [&str; 5], keys: Option<bool>, limit: usize) {
        let charge = 32 + file.len() + parts.iter().map(|s| s.len()).sum::<usize>();
        match self {
            Self::Store(s) => Arc::make_mut(s).insert(file, parts, keys, charge, limit),
            Self::Compare {
                installed,
                flat,
                used,
                pages,
            } => {
                if pages.is_none() && installed.pages.is_none() && charge <= limit - *used {
                    flat.route(file, parts, keys);
                    *used += charge;
                    return;
                }
                if pages.is_none() {
                    *pages = Some((
                        Arc::new(installed.directory(limit)),
                        flat.decisions(),
                        flat.work().1,
                    ));
                    *flat = FlatScripts::default();
                }
                let (base, seen, bytes) = pages.as_mut().unwrap();
                let item = ScriptPages::new(file, parts, keys, limit);
                *bytes += item.bytes();
                seen.insert(
                    file.to_owned(),
                    base.get(file).is_some_and(|old| old.matches(&item)),
                );
            }
        }
    }
    fn against(&self) -> Self {
        let Self::Store(base) = self else {
            unreachable!()
        };
        Self::Compare {
            installed: base.clone(),
            flat: base.flat.against(),
            used: 0,
            pages: None,
        }
    }
    fn matches(&self, other: &Self) -> bool {
        let Self::Store(a) = self else { return false };
        match other {
            Self::Store(b) => a.compare(b, 1 << 30),
            Self::Compare {
                installed,
                flat,
                pages,
                ..
            } => {
                Arc::ptr_eq(a, installed)
                    && match pages {
                        Some((base, seen, _)) => {
                            seen.len() == base.len() && seen.values().all(|v| *v)
                        }
                        None => a
                            .pages
                            .as_ref()
                            .map_or_else(|| a.flat.matches(flat), |p| p.is_empty()),
                    }
            }
        }
    }
    fn work(&self) -> (usize, usize, usize) {
        match self {
            Self::Store(s) => match &s.pages {
                None => s.flat.work(),
                Some(p) => {
                    let bytes = p.values().map(|v| v.bytes()).sum();
                    (p.len(), bytes, bytes)
                }
            },
            Self::Compare { flat, pages, .. } => match pages {
                None => flat.work(),
                Some((_, seen, bytes)) => (seen.len(), *bytes, 0),
            },
        }
    }
}

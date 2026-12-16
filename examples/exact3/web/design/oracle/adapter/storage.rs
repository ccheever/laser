use design_storage::host::Session as ScriptSession;
use std::cell::RefCell;

// Borrow the native owner for a single call. It owns all installed bytes
// and all verdicts. A row loan is an independent temporary copy.
pub(crate) struct StoredScripts(RefCell<ScriptSession>);

impl Default for StoredScripts {
    fn default() -> Self {
        let mut s = ScriptSession::new(1).unwrap();
        s.create(0).unwrap();
        Self(RefCell::new(s))
    }
}

impl StoredScripts {
    fn size(&self) -> u32 {
        self.0.borrow_mut().count(0).unwrap()
    }

    fn row(&self, slot: u32, text: &mut Vec<u8>) -> [u32; 8] {
        let mut s = self.0.borrow_mut();
        let mut f = [0; 8];
        let mut n = s.copy_row(0, slot, text, &mut f).unwrap();
        if n <= -2 {
            text.resize((-2 - n) as usize, 0);
            n = s.copy_row(0, slot, text, &mut f).unwrap();
        }
        text.truncate(usize::try_from(n).unwrap());
        f
    }

    fn compare(&self, text: &[u8], spans: &[u32]) -> (u8, u64) {
        let packed = self.0.borrow_mut().compare(0, text, spans).unwrap();
        let pair = u64::try_from(packed).unwrap();
        ((pair % 2) as u8, pair / 2)
    }

    fn copy(&self, verdicts: bool) -> Self {
        let output = Self::default();
        let mut data = Vec::new();
        let mut charge = self.0.borrow_mut().work(0).unwrap();
        for i in 0..self.size() {
            let fields = self.row(i, &mut data);
            let mut to = output.0.borrow_mut();
            let rc = if verdicts {
                // The charge is cumulative over all original submissions.
                let cost = std::mem::take(&mut charge);
                to.mark(0, &data, fields[7] as u8, cost)
            } else {
                to.store(0, &data, &fields[..7])
            };
            assert_eq!(rc.unwrap(), 0);
        }
        output
    }
}

impl Clone for StoredScripts {
    fn clone(&self) -> Self {
        self.copy(false)
    }
}

pub(crate) enum FlatScripts {
    Store(Arc<StoredScripts>),
    Compare {
        installed: Arc<StoredScripts>,
        seen: StoredScripts,
    },
}
impl Default for FlatScripts {
    fn default() -> Self {
        Self::Store(Arc::default())
    }
}
impl Clone for FlatScripts {
    fn clone(&self) -> Self {
        match self {
            Self::Store(s) => Self::Store(s.clone()),
            Self::Compare { installed, seen } => Self::Compare {
                installed: installed.clone(),
                seen: seen.copy(true),
            },
        }
    }
}
impl FlatScripts {
    pub fn route(&mut self, file: &str, parts: [&str; 5], keys: Option<bool>) {
        let mut row = Vec::with_capacity(file.len() + parts.iter().map(|p| p.len()).sum::<usize>());
        let mut fields = [0; 7];
        for (i, s) in std::iter::once(file).chain(parts).enumerate() {
            row.extend_from_slice(s.as_bytes());
            fields[i] = u32::try_from(s.len()).unwrap();
        }
        fields[6] = keys.map_or(0, |v| 1 + v as u32);
        let status = match self {
            Self::Store(base) => Arc::make_mut(base).0.get_mut().store(0, &row, &fields),
            Self::Compare { installed, seen } => {
                let (same, cost) = installed.compare(&row, &fields);
                seen.0.get_mut().mark(0, file.as_bytes(), same, cost)
            }
        };
        assert_eq!(status.unwrap(), 0);
    }

    fn against(&self) -> Self {
        let Self::Store(base) = self else {
            unreachable!()
        };
        Self::Compare {
            installed: base.clone(),
            seen: StoredScripts::default(),
        }
    }

    fn matches(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Store(a), Self::Store(b)) => {
                let mut buf = Vec::new();
                a.size() == b.size()
                    && (0..a.size()).all(|i| {
                        let f = a.row(i, &mut buf);
                        b.compare(&buf, &f[..7]).0 == 1
                    })
            }
            (Self::Store(a), Self::Compare { installed, seen }) => seen
                .0
                .borrow_mut()
                .agrees(0, Arc::ptr_eq(a, installed), a.size())
                .unwrap(),
            _ => false,
        }
    }

    fn work(&self) -> (usize, usize, usize) {
        let data = match self {
            Self::Store(s) => s.as_ref(),
            Self::Compare { seen, .. } => seen,
        };
        let count = data.size() as usize;
        let bytes = usize::try_from(data.0.borrow_mut().work(0).unwrap()).unwrap();
        (
            count,
            bytes,
            if matches!(self, Self::Store(_)) {
                bytes
            } else {
                0
            },
        )
    }
}

include!("pages.rs");
impl FlatScripts {
    fn visit(&self, mut emit: impl FnMut(&str, [&str; 5], Option<bool>)) {
        let Self::Store(log) = self else {
            unreachable!()
        };
        let mut buf = Vec::new();
        for i in 0..log.size() {
            let fields = log.row(i, &mut buf);
            unpack(&buf, &fields, &mut emit)
        }
    }
    fn decisions(&self) -> Decisions {
        let Self::Compare { seen, .. } = self else {
            unreachable!()
        };
        let mut buf = Vec::new();
        (0..seen.size())
            .map(|i| {
                let fields = seen.row(i, &mut buf);
                (
                    std::str::from_utf8(&buf).unwrap().to_owned(),
                    fields[7] != 0,
                )
            })
            .collect()
    }
}

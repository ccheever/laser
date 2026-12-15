use crate::{generate::Family, lc as k};
use std::{fmt, ops::Range};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Set {
    Development,
    HeldOut,
}
impl Set {
    pub const BOTH: [Self; 2] = [Self::Development, Self::HeldOut];
    pub fn name(self) -> &'static str {
        static NAMES: [std::sync::OnceLock<String>; 2] = [const { std::sync::OnceLock::new() }; 2];
        NAMES[self as usize]
            .get_or_init(|| text(16, |b| k::lc_ranges_set_name(self as u32, b).unwrap()))
    }
}
fn text(cap: usize, write: impl FnOnce(&mut [u8]) -> i64) -> String {
    let mut buf = vec![0; cap];
    let used = usize::try_from(write(&mut buf)).unwrap();
    buf.truncate(used);
    String::from_utf8(buf).unwrap()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Corpus {
    pub family: Option<Family>,
    id: u32,
}
// Only the static constants are shared with Rust. No stored seed bounds.
pub const PER_FAMILY: u64 = 500;
pub const LEGACY: Corpus = Corpus {
    family: None,
    id: 0,
};
pub const CORPORA: &[Corpus] = &[
    LEGACY,
    Corpus {
        family: Some(Family::Wrapping),
        id: 1,
    },
    Corpus {
        family: Some(Family::Inline),
        id: 2,
    },
    Corpus {
        family: Some(Family::Floats),
        id: 3,
    },
    Corpus {
        family: Some(Family::Scroll),
        id: 4,
    },
    Corpus {
        family: Some(Family::Margins),
        id: 5,
    },
    Corpus {
        family: Some(Family::Sizing),
        id: 6,
    },
    Corpus {
        family: Some(Family::Replaced),
        id: 7,
    },
    Corpus {
        family: Some(Family::Deep),
        id: 8,
    },
    Corpus {
        family: Some(Family::Columns),
        id: 9,
    },
    Corpus {
        family: Some(Family::LineClamp),
        id: 10,
    },
    Corpus {
        family: Some(Family::ButtonContent),
        id: 11,
    },
    Corpus {
        family: Some(Family::GridStyle),
        id: 12,
    },
    Corpus {
        family: Some(Family::LengthMath),
        id: 13,
    },
];
impl Corpus {
    pub fn current(self) -> bool {
        k::lc_ranges_current(self.id).unwrap()
    }
    pub fn captures_column_fragments(self) -> bool {
        k::lc_ranges_captures_column_fragments(self.id).unwrap()
    }
    pub fn len(self) -> u64 {
        k::lc_ranges_len(self.id).unwrap()
    }
    pub fn seeds(self, set: Set) -> Range<u64> {
        let start = k::lc_ranges_seeds(self.id, set as u32).unwrap();
        start..start + self.len()
    }
    pub fn families(&self) -> &[Family] {
        let first = k::lc_ranges_families(self.id, 0).unwrap();
        if first == 0 {
            return &Family::LEGACY;
        }
        let f = self.family.as_ref().unwrap();
        assert_eq!(first, *f as u32);
        std::slice::from_ref(f)
    }
    pub fn containing(seed: u64, set: Set) -> Option<Self> {
        CORPORA
            .get(k::lc_ranges_containing(seed, set as u32).unwrap() as usize)
            .copied()
    }
    pub fn for_seed(seed: u64) -> Self {
        *CORPORA
            .get(k::lc_ranges_for_seed(seed).unwrap() as usize)
            .expect("seed belongs to a declared range")
    }
    pub fn file(self, name: &str) -> String {
        text(name.len() + 17, |b| {
            k::lc_ranges_file(self.id, name.as_bytes(), b).unwrap()
        })
    }
}
impl fmt::Display for Corpus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&text(16, |b| k::lc_ranges_name(self.id, b).unwrap()))
    }
}
#[cfg(test)]
pub fn seeds(set: Set) -> impl Iterator<Item = u64> {
    (0..).map_while(move |i| {
        let seed = k::lc_ranges_seed_at(set as u32, i).unwrap();
        (seed != u64::MAX).then_some(seed)
    })
}
pub fn selected(name: &str) -> Result<Corpus, String> {
    CORPORA
        .get(k::lc_ranges_selected(name.as_bytes()).unwrap() as usize)
        .copied()
        .ok_or_else(|| {
            text(name.len() + 256, |b| {
                k::lc_ranges_error(name.as_bytes(), b).unwrap()
            })
        })
}

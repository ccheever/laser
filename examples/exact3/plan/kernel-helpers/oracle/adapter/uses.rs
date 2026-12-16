use crate::{k, pack, scratch};
use exact_plan::Plan;
pub use exact_plan::units::Units;
use std::fmt;
use std::sync::OnceLock;

// The adapter inserts the original enum and ALL declaration here.
impl Capability {
    pub fn name(self) -> &'static str {
        static NAMES: OnceLock<[String; 37]> = OnceLock::new();
        &NAMES.get_or_init(|| {
            std::array::from_fn(|i| {
                let mut s = vec![0; 64];
                let n = k::kh_name(i as u32, &mut s).unwrap();
                crate::text(s, n)
            })
        })[self as usize]
    }
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .get(k::kh_from_name(name.as_bytes()).unwrap() as usize)
            .copied()
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Uses(u64);
impl Uses {
    pub const NONE: Self = Self(0);
    pub fn with(self, c: Capability) -> Self {
        Self(k::kh_with_cap(self.0, c as u32).unwrap())
    }
    pub fn has(self, c: Capability) -> bool {
        k::kh_has(self.0, c as u32).unwrap()
    }
    pub fn with_grants(self, s: &str) -> Self {
        Self(k::kh_with_grants(self.0, s.as_bytes()).unwrap())
    }
    pub fn beyond(self, other: Self) -> Self {
        Self(k::kh_beyond(self.0, other.0).unwrap())
    }
    pub fn is_empty(self) -> bool {
        k::kh_is_empty(self.0).unwrap()
    }
    pub fn iter(self) -> impl Iterator<Item = Capability> {
        // K walks the set while the call runs; the iterator holds its answer.
        let mut all = vec![];
        let mut start = 0;
        loop {
            let next = k::kh_next(self.0, start).unwrap();
            let Some(c) = Capability::ALL.get(next as usize) else {
                break;
            };
            all.push(*c);
            start = next + 1;
        }
        all.into_iter()
    }
}
impl fmt::Display for Uses {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut buf = [0; 512];
        let n = k::kh_display(self.0, &mut buf).unwrap();
        f.write_str(std::str::from_utf8(&buf[..n as usize]).unwrap())
    }
}
fn scan(p: &[u8]) -> u64 {
    let (mut j, mut d) = scratch(p);
    let r = k::kh_uses(p, &mut j, &mut d).unwrap();
    assert_ne!(r, u64::MAX);
    r
}
pub fn uses(p: &Plan) -> Uses {
    let data = pack::plan(p, &[]);
    Uses(k::kh_uses_units(&data, scan(&data)).unwrap())
}
pub fn uses_units(u: &(impl Units + ?Sized)) -> Uses {
    let mut extra = vec![];
    u.each_unit(&mut |c| extra.push(c));
    let data = pack::plan(u.plan(), &extra);
    Uses(k::kh_uses_units(&data, scan(&data)).unwrap())
}
pub fn runs_sounds(p: &Plan) -> bool {
    scan(&pack::plan(p, &[])) & (1 << 40) != 0
}
pub fn uses_midi(p: &Plan) -> bool {
    scan(&pack::plan(p, &[])) & (1 << 41) != 0
}
pub fn keeps_midi(p: &Plan) -> bool {
    scan(&pack::plan(p, &[])) & (1 << 42) != 0
}
pub fn uses_picture_in_picture(p: &Plan) -> bool {
    scan(&pack::plan(p, &[])) & (1 << 43) != 0
}
pub fn chooses_locale(p: &Plan) -> bool {
    scan(&pack::plan(p, &[])) & (1 << 44) != 0
}
pub fn svg_filters(p: &Plan) -> bool {
    scan(&pack::plan(p, &[])) & (1 << 45) != 0
}
pub fn svg_islands(p: &Plan) -> bool {
    scan(&pack::plan(p, &[])) & (1 << 46) != 0
}

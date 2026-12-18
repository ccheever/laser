//! @ref LLP 0049.019.004#revision — facts for local addresses.
//! A definition has a finite set of possible relative byte offsets.
//! Keep the evidence for each alternative separately, even at a join.
use super::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Index {
    Literal {
        pc: usize,
        value: u32,
    },
    Mask {
        pc: usize,
        source: usize,
        literal: usize,
        mask: u32,
        left: bool,
    },
    Zeros {
        pc: usize,
        source: usize,
        lo: u32,
        hi: u32,
    },
}

impl Index {
    pub fn bounds(self) -> (u32, u32) {
        match self {
            Self::Literal { value, .. } => (value, value),
            Self::Mask { mask, .. } => (0, mask),
            Self::Zeros { lo, hi, .. } => (hi.leading_zeros(), lo.leading_zeros()),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Transfer {
    Move(usize),
    Choose(usize, bool),
    Add(usize, Index, u32),
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Route {
    pub adr: usize,
    pub steps: Vec<Transfer>,
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Addresses {
    pub routes: BTreeSet<Route>,
    offsets: BTreeSet<i64>,
}

impl Addresses {
    fn initial(pc: usize, byte: i64) -> Self {
        Self {
            routes: BTreeSet::from([Route {
                adr: pc,
                steps: vec![],
            }]),
            offsets: BTreeSet::from([byte]),
        }
    }

    fn map(&self, op: Transfer) -> Result<Self> {
        let offsets = if let Transfer::Add(_, index, shift) = op {
            let (lo, hi) = index.bounds();
            if shift > 12 || (u64::from(hi - lo) + 1) * self.offsets.len() as u64 > 4096 {
                return Err("dispatch offset set exceeds inspection limit".into());
            }
            self.offsets
                .iter()
                .flat_map(|&base| (lo..=hi).map(move |i| base + (i64::from(i) << shift)))
                .collect()
        } else {
            self.offsets.clone()
        };
        let routes = self
            .routes
            .iter()
            .cloned()
            .map(|mut path| {
                path.steps.push(op);
                path
            })
            .collect();
        Ok(Self { routes, offsets })
    }

    pub(super) fn destinations(&self) -> Result<Vec<usize>> {
        self.offsets
            .iter()
            .map(|&addr| {
                if addr < 0 || addr % 4 != 0 {
                    return Err("dispatch leaves procedure or misses alignment".into());
                }
                Ok(addr as usize / 4)
            })
            .collect()
    }
}

// Intern immutable facts so repeatedly visiting a join keeps the
// fixed-point state small and equal alternatives are idempotent.
#[derive(Default)]
pub(super) struct Facts {
    ids: BTreeMap<Rc<Addresses>, usize>,
    facts: Vec<Rc<Addresses>>,
    size: usize,
}

impl Facts {
    pub fn get(&self, id: usize) -> &Addresses {
        &self.facts[id]
    }

    fn intern(&mut self, fact: Addresses) -> Result<usize> {
        if let Some(id) = self.ids.get(&fact) {
            return Ok(*id);
        }
        let cost = fact.routes.iter().map(|r| 1 + r.steps.len()).sum::<usize>();
        // Lean checks sums before deduplication. Bound that work as
        // well as the smaller Rust set, including overlapping images.
        let mut budget = 4096u64;
        for path in &fact.routes {
            let mut terms = 1u64;
            for &step in &path.steps {
                if let Transfer::Add(_, i, _) = step {
                    let (lo, hi) = i.bounds();
                    terms = terms.saturating_mul(u64::from(hi - lo) + 1);
                }
            }
            budget = budget
                .checked_sub(terms)
                .ok_or("dispatch sum exceeds replay limit")?;
        }
        self.size += cost + fact.offsets.len();
        if cost > 256 || fact.offsets.len() > 4096 || self.size > 65536 {
            return Err("dispatch evidence exceeds inspection limit".into());
        }
        let id = self.facts.len();
        let fact = Rc::new(fact);
        self.ids.insert(Rc::clone(&fact), id);
        self.facts.push(fact);
        Ok(id)
    }
    pub fn initial(&mut self, pc: usize, byte: i64) -> Result<usize> {
        self.intern(Addresses::initial(pc, byte))
    }
    pub fn extend(&mut self, id: usize, op: Transfer) -> Result<usize> {
        self.intern(self.get(id).map(op)?)
    }
    pub fn union(&mut self, a: usize, b: usize) -> Result<usize> {
        if a == b {
            return Ok(a);
        }
        let mut value = self.get(a).clone();
        value.routes.extend(self.get(b).routes.iter().cloned());
        value.offsets.extend(&self.get(b).offsets);
        self.intern(value)
    }
}

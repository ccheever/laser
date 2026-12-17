//! @ref LLP 0049.009.000#revision — a status describes possible exits.
//! An exit carries no authority over the contents of a buffer.
use super::Result;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Values {
    All,
    Only(u64),
    Except(u64),
}

impl Values {
    pub(super) fn overlaps(self, other: Self) -> bool {
        match (self, other) {
            (Self::Only(a), Self::Only(b)) => a == b,
            (Self::Only(a), Self::Except(b)) | (Self::Except(a), Self::Only(b)) => a != b,
            _ => true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Effect {
    Same,
    Set(bool),
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Fact {
    pub known: Option<bool>,
    effect: Effect,
}

impl Fact {
    pub const ENTRY: Self = Self {
        known: None,
        effect: Effect::Same,
    };
    fn apply(self, e: Effect) -> Self {
        match e {
            Effect::Same => self,
            Effect::Set(b) => Self {
                known: Some(b),
                effect: e,
            },
            Effect::Unknown => Self {
                known: None,
                effect: e,
            },
        }
    }
    fn meet(self, other: Self) -> Self {
        Self {
            known: if self.known == other.known {
                self.known
            } else {
                None
            },
            effect: if self.effect == other.effect {
                self.effect
            } else {
                Effect::Unknown
            },
        }
    }
}

pub(super) type Slots<'s> = BTreeMap<&'s str, Fact>;

#[derive(Clone)]
pub(super) struct Exit<'s> {
    pub values: Values,
    slots: Slots<'s>,
}

impl<'s> Exit<'s> {
    pub fn apply(&self, slots: &Slots<'s>, actuals: &BTreeMap<&str, &'s str>) -> Exit<'s> {
        let mut after = slots.clone();
        for (formal, post) in &self.slots {
            let id = actuals[formal];
            // Preserve both halves of the summary. A helper can establish
            // that an unmodified slot is live by returning on a live guard.
            // A known caller fact about an unchanged slot also survives.
            let mut fact = slots[id].apply(post.effect);
            fact.known = fact.known.or(post.known);
            after.insert(id, fact);
        }
        Exit {
            values: self.values,
            slots: after,
        }
    }
}

impl<'s> Exit<'s> {
    pub fn new(values: Values, slots: Slots<'s>) -> Self {
        Self { values, slots }
    }
    // Keep no relational knowledge after the immediate test. Infeasible
    // arms conservatively forget facts as well, so they still typecheck.
    fn join(edges: &[Self], pattern: Values, slots: &mut Slots<'s>) {
        for (name, fact) in slots {
            *fact = edges
                .iter()
                .filter(|e| e.values.overlaps(pattern))
                .map(|e| e.slots[name])
                .reduce(Fact::meet)
                .unwrap_or(Fact::ENTRY.apply(Effect::Unknown));
        }
    }
}

#[derive(Default, Clone)]
pub(super) struct Flow<'s> {
    pub slots: Slots<'s>,
    pub held: BTreeMap<&'s str, (&'s str, Fact)>,
    pub values: BTreeMap<&'s str, Values>,
    pub pending: Option<(&'s str, Vec<Exit<'s>>)>,
}

impl<'s> Flow<'s> {
    pub fn require(&self, s: &str, live: bool) -> Result<()> {
        match self.slots.get(s) {
            Some(f) if f.known == Some(live) => Ok(()),
            Some(f) => Err(format!(
                "expected {s} {} (current fact {f:?})",
                if live { "live" } else { "empty" }
            )),
            None => Err(format!("expected storage slot {s}")),
        }
    }
    pub fn set(&mut self, s: &'s str, live: bool) {
        self.slots.insert(s, Fact::ENTRY.apply(Effect::Set(live)));
    }
    pub fn take(&mut self, x: &'s str, s: &'s str) -> Result<()> {
        self.require(s, true)?;
        self.held.insert(x, (s, self.slots[s]));
        self.set(s, false);
        Ok(())
    }
    pub fn put(&mut self, s: &'s str, x: &str) -> Result<()> {
        self.require(s, false)?;
        let (origin, before) = self
            .held
            .remove(x)
            .ok_or_else(|| format!("missing or consumed token {x}"))?;
        if origin == s {
            self.slots.insert(s, before);
        } else {
            self.set(s, true);
        }
        Ok(())
    }
    pub fn split(&mut self, x: &'s str, op: &str, k: u64) -> Result<Self> {
        let mut yes = Values::Only(k);
        let mut no = Values::Except(k);
        if op == "!=" {
            std::mem::swap(&mut yes, &mut no);
        }
        if !matches!(op, "!=" | "==") {
            if self.pending.is_some() {
                return Err("test boundary status with == or !=".into());
            }
            return Ok(self.clone());
        }
        let call = self.pending.take();
        let mut arm = self.clone();
        if let Some((result, edges)) = call {
            if result != x {
                return Err(format!("test {result} immediately"));
            }
            Exit::join(&edges, yes, &mut arm.slots);
            Exit::join(&edges, no, &mut self.slots);
        }
        // Replacing an older refinement by a superset of the current
        // branch is conservative. No slot relation survives.
        arm.values.insert(x, yes);
        self.values.insert(x, no);
        Ok(arm)
    }
    pub fn finish(self, x: &str, v: Values, exits: &mut Vec<Exit<'s>>) -> Result<()> {
        if !self.held.is_empty() {
            return Err("unconsumed storage token at return".into());
        }
        match self.pending {
            Some((name, edges)) if name == x => exits.extend(edges),
            Some((name, _)) => return Err(format!("return or test {name} immediately")),
            None => exits.push(Exit::new(v, self.slots)),
        }
        if exits.len() > 512 {
            return Err("more than 512 storage exit cases".into());
        }
        Ok(())
    }
}

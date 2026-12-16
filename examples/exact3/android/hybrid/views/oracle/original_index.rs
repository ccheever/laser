use std::collections::{BTreeMap, BTreeSet};

pub type Live = BTreeSet<u32>;
pub type Flags = BTreeMap<u32, (bool, bool)>;

pub fn index(live: &Live, flags: &Flags, events: Vec<u32>) -> (Vec<u32>, Vec<u32>) {
    let mut ids = live.clone();
    ids.extend(flags.keys().copied());
    ids.extend(events);
    (ids.into_iter().collect(), live.iter().copied().collect())
}

pub fn mark(flags: &Flags, id: u32) -> u32 {
    flags
        .get(&id)
        .map_or(0, |&(inert, covered)| 4 + inert as u32 + 2 * covered as u32)
}

#[cfg(test)]
pub fn has(live: &Live, id: u32) -> bool {
    live.contains(&id)
}

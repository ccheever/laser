use crate::ca::{ask, k, text};
use crate::ca_input::Tape;
pub(super) struct Index {
    keys: Tape,
    ordinals: Vec<usize>,
}
impl Index {
    fn new<'a>(names: impl Iterator<Item = &'a str>) -> Self {
        let mut keys = act::index(names);
        let (_, bytes) = ask(k::ct_calls_index, &keys.p, keys.a.as_bytes(), "", "", &[]);
        keys.p.extend(
            bytes
                .chunks_exact(4)
                .map(|b| u32::from_le_bytes(b.try_into().unwrap())),
        );
        keys.p[1] = 1;
        Self {
            ordinals: (0..keys.p[0] as usize).collect(),
            keys,
        }
    }
    pub(super) fn get(&self, name: &str) -> Option<&usize> {
        let (i, _) = text(k::ct_calls_index, &self.keys.p, &self.keys.a, name, "", "");
        i.checked_sub(1).map(|n| &self.ordinals[n as usize])
    }
}
pub(super) struct Names<'c> {
    pub(super) c: &'c Component,
    states: Index,
    mutations: Index,
    pub(super) actions: Index,
}
impl<'c> Names<'c> {
    pub(super) fn new(c: &'c Component) -> Self {
        Self {
            c,
            states: Index::new(c.states.iter().map(|b| b.name.as_str())),
            mutations: Index::new(c.mutations.iter().map(|b| b.name.as_str())),
            actions: Index::new(c.actions.iter().map(|a| a.name.as_str())),
        }
    }
}

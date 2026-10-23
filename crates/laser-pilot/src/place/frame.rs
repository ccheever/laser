//! @ref LLP 0007#pilot-call-representation--2026-10-23 — P57 keeps slots in the world, with names for inspection
use super::Place;
use laser_core::NodeId;
use std::{collections::BTreeMap, sync::Arc};

#[derive(Debug)]
pub struct FrameLayout {
    pub id: NodeId,
    pub names: Vec<String>,
    indices: BTreeMap<String, usize>,
}
impl FrameLayout {
    pub fn new(id: NodeId, names: impl IntoIterator<Item = String>) -> Self {
        let mut names: Vec<_> = names.into_iter().collect();
        names.sort();
        names.dedup();
        let indices = names
            .iter()
            .cloned()
            .enumerate()
            .map(|(i, n)| (n, i))
            .collect();
        Self { id, names, indices }
    }
    pub fn index(&self, name: &str) -> Option<usize> {
        self.indices.get(name).copied()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub layout: Option<Arc<FrameLayout>>,
    slots: Vec<Option<Place>>,
    named: BTreeMap<String, Place>,
}
impl From<BTreeMap<String, Place>> for Frame {
    fn from(named: BTreeMap<String, Place>) -> Self {
        Self {
            named,
            ..Self::default()
        }
    }
}
impl Frame {
    pub fn new(layout: Arc<FrameLayout>) -> Self {
        Self {
            slots: vec![None; layout.names.len()],
            layout: Some(layout),
            named: BTreeMap::new(),
        }
    }
    pub fn slot(&self, scope: NodeId, index: usize) -> Option<&Place> {
        (self.layout.as_ref()?.id == scope)
            .then(|| self.slots.get(index)?.as_ref())
            .flatten()
    }
    pub fn set_slot(&mut self, index: usize, place: Place) {
        self.slots[index] = Some(place);
    }
    pub fn insert(&mut self, name: String, place: Place) -> Option<Place> {
        if let Some(index) = self.layout.as_ref().and_then(|l| l.index(&name)) {
            self.slots[index].replace(place)
        } else {
            self.named.insert(name, place)
        }
    }
    pub fn get(&self, name: &str) -> Option<&Place> {
        self.layout
            .as_ref()
            .and_then(|l| l.index(name))
            .and_then(|i| self.slots[i].as_ref())
            .or_else(|| self.named.get(name))
    }
    pub fn get_mut(&mut self, name: &str) -> Option<&mut Place> {
        if let Some(index) = self.layout.as_ref().and_then(|l| l.index(name)) {
            self.slots[index].as_mut()
        } else {
            self.named.get_mut(name)
        }
    }
    pub fn values(&self) -> impl Iterator<Item = &Place> {
        self.iter().map(|(_, place)| place)
    }
    pub fn values_mut(&mut self) -> impl Iterator<Item = &mut Place> {
        self.named
            .values_mut()
            .chain(self.slots.iter_mut().flatten())
    }
    pub fn iter(&self) -> impl Iterator<Item = (&String, &Place)> {
        // Bounded retention traversal must see the original name order, including
        // dynamic authority and contract bindings that have no checked slot.
        let mut named = self.named.iter().peekable();
        let mut slots = self
            .layout
            .iter()
            .flat_map(|l| l.names.iter().zip(&self.slots))
            .filter_map(|(name, place)| place.as_ref().map(|p| (name, p)))
            .peekable();
        std::iter::from_fn(move || {
            let take_named = match (named.peek(), slots.peek()) {
                (Some((a, _)), Some((b, _))) => a < b,
                (Some(_), None) => true,
                _ => false,
            };
            if take_named {
                named.next()
            } else {
                slots.next()
            }
        })
    }
    pub fn retain(&mut self, mut keep: impl FnMut(&String, &mut Place) -> bool) {
        self.named.retain(&mut keep);
        if let Some(layout) = &self.layout {
            for (name, slot) in layout.names.iter().zip(&mut self.slots) {
                if slot.as_mut().is_some_and(|p| !keep(name, p)) {
                    *slot = None;
                }
            }
        }
    }
    pub fn clear(&mut self) {
        self.named.clear();
        self.slots.fill(None);
    }
}

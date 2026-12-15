use ce_bindings as k;
use exact_core::scene_delta::TextNode;
use exact_core_plan::{paint::Reader, Site};
use exact_scene::Tables;

pub(super) fn can_change(_: &exact_plan::Plan, _: Site) -> bool {
    k::ce_absent_can_change().unwrap()
}

#[derive(Default)]
pub(super) struct Stacking;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Inputs(u64);

impl Inputs {
    pub fn has_effect(self) -> bool {
        k::ce_absent_effect(self.0).unwrap()
    }
    pub fn read(_: &Reader<'_>, _: &TextNode, _: Site, _: bool) -> Self {
        Self(k::ce_absent_read().unwrap())
    }
}

impl Stacking {
    pub fn visit(&mut self, node: u32, inputs: Inputs) {
        k::ce_absent_visit(node, inputs.0).unwrap();
    }
    pub fn publish(self, _: &mut Tables, _: &Reader<'_>) {
        k::ce_absent_publish().unwrap();
    }
}

pub(super) type Written = ();

#[derive(Clone, PartialEq)]
pub(super) struct Retained;

fn key(id: exact_core::SlotId) -> u64 {
    u64::from(id.generation) << 32 | u64::from(id.slot)
}

impl Retained {
    pub fn new(_: &Written) -> Self {
        k::ce_absent_new().unwrap();
        Self
    }
    pub fn insert(&mut self, id: exact_core::SlotId, inputs: Inputs) {
        k::ce_absent_insert(key(id), inputs.0).unwrap();
    }
    pub fn remove(&mut self, id: &exact_core::SlotId) {
        k::ce_absent_remove(key(*id)).unwrap();
    }
    pub fn get(&self, id: &exact_core::SlotId) -> Option<&Inputs> {
        assert!(!k::ce_absent_get(key(*id)).unwrap());
        None
    }
    pub fn is_empty(&self) -> bool {
        k::ce_absent_empty().unwrap()
    }
}

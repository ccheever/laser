use super::{run, text, Doc};
fn visits(bytes:&mut &[u8])->usize {
    let n=u64::from_le_bytes(bytes[..8].try_into().unwrap());
    *bytes=&bytes[8..];
    usize::try_from(n).expect("visit count exceeds usize")
}
use contract_syntax::{Component, Expanded, Expr, File, PropertyKind};
use std::collections::{BTreeMap, BTreeSet};
fn byte(b: &mut &[u8]) -> u8 {
    let n = b[0];
    *b = &b[1..];
    n
}
fn list(b: &mut &[u8]) -> Vec<String> {
    let mut v = vec![];
    while byte(b) != 0 {
        v.push(text(b))
    }
    v
}
fn names(b: &mut &[u8]) -> BTreeSet<String> {
    list(b).into_iter().collect()
}
fn member(b: &mut &[u8]) -> Option<String> {
    match b[0] {
        0 => { byte(b); None }
        253 => {
            *b = &b[2..];
            Some(String::new())
        }
        _ => Some(text(b)),
    }
}
fn chain(b: &mut &[u8]) -> Vec<String> {
    let mut v = vec![];
    while let Some(n) = member(b) {
        v.push(n)
    }
    v
}
fn action(b: &mut &[u8]) -> ActionFootprint {
    let mut writes = BTreeMap::new();
    while byte(b) != 0 {
        writes.insert(text(b), chain(b));
    }
    ActionFootprint {
        writes,
        nav_verbs: names(b),
        capabilities: names(b),
        unresolved: list(b),
        visited: visits(b),
    }
}
fn effect(b: &mut &[u8]) -> EffectFootprint {
    let mut e = EffectFootprint {
        owned_slots: names(b),
        read_shared: names(b),
        write_shared: names(b),
        sources: names(b),
        mutations: names(b),
        nav_verbs: names(b),
        capabilities: names(b),
        ..Default::default()
    };
    let n = byte(b);
    e.touches_focus = n & 1 != 0;
    e.touches_layout_visible = n & 2 != 0;
    e.arms_timer = n & 4 != 0;
    e.reads_clock = n & 8 != 0;
    e.uses_shared_queue = n & 16 != 0;
    e
}
impl EffectFootprint {
    pub fn is_isolated(&self) -> bool {
        run(21, &Doc::isolated(self))[0] != 0
    }
}
pub fn compute_footprints(file: &File, expanded: &Expanded) -> ProgramFootprints {
    let data = run(17, &Doc::expanded(file, expanded));
    let mut b = &data[..];
    let mut components = BTreeMap::new();
    while byte(&mut b) != 0 {
        components.insert(text(&mut b), effect(&mut b));
    }
    let root = effect(&mut b);
    let mut actions = BTreeMap::new();
    while byte(&mut b) != 0 {
        actions.insert(text(&mut b), action(&mut b));
    }
    ProgramFootprints {
        components,
        root,
        actions,
        clock: action(&mut b),
    }
}
pub fn check_locality(f: &ProgramFootprints, r: &BTreeSet<String>) -> Locality {
    let data = run(19, &Doc::local(f, r));
    let mut b = &data[..];
    if byte(&mut b) != 0 {
        Locality::ComponentLocal {
            component: text(&mut b),
        }
    } else {
        Locality::WholeProgram {
            reason: text(&mut b),
        }
    }
}
pub fn expr_read_slots(c: &Component, e: &Expr) -> BTreeSet<String> {
    names(&mut &run(18, &Doc::read(c, e))[..])
}
pub fn check_only_writes(f: &ProgramFootprints, k: &PropertyKind, r: &[String]) -> FrameVerdict {
    let data = run(20, &Doc::frame(f, k, r));
    let mut b = &data[..];
    if byte(&mut b) != 0 {
        FrameVerdict::Checked {
            visited: visits(&mut b),
            writes: chain(&mut b).into_iter().collect(),
        }
    } else {
        FrameVerdict::Unknown {
            offending_slot: member(&mut b),
            call_chain: chain(&mut b),
            reason: text(&mut b),
        }
    }
}

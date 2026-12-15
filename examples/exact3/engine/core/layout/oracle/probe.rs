// Private probe appended to a scratch copy of src/layout_seam.rs as a child
// module, so it can read every private field of a layout row. It drives the
// unmodified session through seeded scripts of public and crate calls. The
// copy reports each change to the box tree where it starts (a mount, a move,
// an unmount, a subscription, a settled box, a kind switch, a root space),
// and after every turn the probe hashes every live row in the K layout of
// layout/tree.lsrk with the answers of the tree's queries.
use super::*;
use crate::{CoreSession, CoreVerdict, RefusalCause};
use crate::style_ir::{Selector, StyleIr, StyleOperand, StylePropId, StyleRule, StyleValue};
use alloc::vec::Vec;
extern crate std;

std::thread_local! {
    static LOG: core::cell::RefCell<Vec<u64>> = const { core::cell::RefCell::new(Vec::new()) };
}
fn record(words: [u64; 8]) {
    LOG.with(|l| l.borrow_mut().extend(words));
}
fn pack(id: Option<SlotId>) -> u64 {
    id.map_or(0, |id| id.bits() + 1)
}
fn word(v: i32) -> u64 {
    u64::from(v as u32)
}

pub(crate) fn mount(seam: &LayoutSeam, id: SlotId) {
    let row = seam.rows.get(id).unwrap();
    record([1, pack(Some(id)), row.kind as u64, pack(row.parent), word(row.space.width), word(row.space.height), 0, 0]);
}
pub(crate) fn place(id: SlotId, parent: SlotId, before: Option<SlotId>) {
    record([2, pack(Some(id)), pack(Some(parent)), pack(before), 0, 0, 0, 0]);
}
pub(crate) fn placed(next: Option<SlotId>) {
    record([3, pack(next), 0, 0, 0, 0, 0, 0]);
}
pub(crate) fn unmount(id: SlotId) {
    record([4, pack(Some(id)), 0, 0, 0, 0, 0, 0]);
}
pub(crate) fn subscribe(seam: &LayoutSeam, id: SlotId, parent: SlotId, old: u16, new: u16) {
    let head = if new == 0 {
        None
    } else {
        seam.rows.get(parent).and_then(|p| p.subscribers.head(new))
    };
    record([5, pack(Some(id)), u64::from(old), u64::from(new), pack(head), 0, 0, 0]);
}
pub(crate) fn settle(delta: &LayoutDelta, same: bool) {
    let r = delta.rect;
    record([
        6,
        pack(Some(delta.id)),
        word(r.x),
        word(r.y),
        word(r.width),
        word(r.height),
        word(delta.baseline),
        u64::from(delta.participates) | u64::from(same) << 1,
    ]);
}
pub(crate) fn switch(id: SlotId, off: LayoutKind, on: LayoutKind, enable: bool) {
    record([7, pack(Some(id)), off as u64, on as u64, u64::from(enable), 0, 0, 0]);
}
pub(crate) fn constrain(id: SlotId, space: Constraints) {
    record([8, pack(Some(id)), word(space.width), word(space.height), 0, 0, 0, 0]);
}

/// A solver double: every staged box gets a rectangle from its place in the
/// staged list (some edges negative), its declared height, a baseline inside
/// it, and a scroll port inset by its border.
#[derive(Default)]
struct Driver {
    staged: Vec<(SlotId, i32, Option<i32>)>,
    committed: Vec<(SlotId, i32, Option<i32>)>,
}
impl LayoutDriver for Driver {
    fn set_root_font(&mut self, _: crate::style_ir::BodyFont) -> Result<bool, CoreFault> {
        Ok(false)
    }
    fn set_text_source(&mut self, _: &TextSource) {}
    fn retire(self: Box<Self>) -> LayoutRetirement {
        Box::new(|| true)
    }
    fn begin(&mut self) {
        self.staged = self.committed.clone();
    }
    fn commit(&mut self) -> bool {
        self.committed = self.staged.clone();
        true
    }
    fn rollback(&mut self) -> Option<u64> {
        self.staged = self.committed.clone();
        Some(0)
    }
    fn mount(
        &mut self,
        id: SlotId,
        _: Option<SlotId>,
        kind: LayoutKind,
        style: &ComputedStyle,
        _: &str,
        _: Option<Constraints>,
    ) -> Result<bool, CoreFault> {
        let h = style.height.length(0)?.unwrap_or(1024);
        let border = style.border.length(0)?.unwrap_or(0);
        self.staged.push((id, h, (kind == LayoutKind::Scroll).then_some(border)));
        Ok(true)
    }
    fn unmount(&mut self, id: SlotId) -> Result<bool, CoreFault> {
        self.staged.retain(|(k, ..)| *k != id);
        Ok(true)
    }
    fn place_before(&mut self, _: SlotId, _: SlotId, _: Option<SlotId>) -> Result<(), CoreFault> {
        Ok(())
    }
    fn set_style(&mut self, id: SlotId, style: &ComputedStyle) -> Result<(), CoreFault> {
        let h = style.height.length(0)?.unwrap_or(1024);
        let border = style.border.length(0)?.unwrap_or(0);
        if let Some(entry) = self.staged.iter_mut().find(|(k, ..)| *k == id) {
            entry.1 = h;
            entry.2 = entry.2.map(|_| border);
        }
        Ok(())
    }
    fn set_text(&mut self, _: SlotId, _: &str) -> Result<bool, CoreFault> {
        Ok(true)
    }
    fn set_kind(&mut self, _: SlotId, _: LayoutKind) -> Result<(), CoreFault> {
        Ok(())
    }
    fn constrain_root(&mut self, _: SlotId, _: Constraints) -> Result<(), CoreFault> {
        Ok(())
    }
    fn flush<'a>(
        &'a mut self,
        _: &'a TextSource,
        emit: &'a mut dyn FnMut(LayoutDelta) -> Result<(), CoreFault>,
    ) -> LayoutFlush<'a> {
        Box::pin(async move {
            for (i, &(id, h, border)) in self.staged.iter().enumerate() {
                let i = i as i32;
                emit(LayoutDelta {
                    id,
                    rect: Rect {
                        x: (i - 3) * 64,
                        y: i * 128,
                        width: 6400 - i * 64,
                        height: h,
                    },
                    baseline: h - (i % 3) * 64,
                    first_line: 0,
                    participates: i % 4 != 3,
                    interior: border.map(|b| {
                        LayoutInterior::Scroll(ScrollBounds {
                            left: b,
                            top: b,
                            width: 6400 - 2 * b,
                            height: h - 2 * b,
                            overflow_width: 6400 - 2 * b,
                            overflow_height: h - b,
                            overflow_bottom: h - b,
                            padding: [0; 4],
                        })
                    }),
                })?;
            }
            Ok(DriverStats::default())
        })
    }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn rule(p: StylePropId, v: StyleValue, last_child: bool) -> StyleRule {
    StyleRule {
        selector: Selector { last_child, ..Selector::default() },
        specificity: 1,
        order: 0,
        property: p,
        operand: StyleOperand::Value(v),
    }
}
/// Sites that inherit different sets of inputs, one by the last-child state.
fn sites() -> Vec<StyleSite> {
    let compile = |rules: &[StyleRule]| StyleSite::new(StyleIr::compile(rules).unwrap());
    alloc::vec![
        StyleSite::default(),
        compile(&[rule(StylePropId::COLOR, StyleValue::Color(7), false)]),
        compile(&[rule(StylePropId::FONT_SIZE, StyleValue::Length(1280), false)]),
        compile(&[
            rule(StylePropId::COLOR, StyleValue::Color(9), false),
            rule(StylePropId::FONT_SIZE, StyleValue::Length(960), false),
        ]),
        compile(&[rule(StylePropId::HEIGHT, StyleValue::Length(2048), false)]),
        compile(&[rule(StylePropId::COLOR, StyleValue::Color(99), true)]),
    ]
}

const KINDS: [LayoutKind; 13] = [
    LayoutKind::Container,
    LayoutKind::Container,
    LayoutKind::Text,
    LayoutKind::Text,
    LayoutKind::AbsentText,
    LayoutKind::Scroll,
    LayoutKind::Metadata,
    LayoutKind::Dialog,
    LayoutKind::Select,
    LayoutKind::Field,
    LayoutKind::ButtonBox,
    LayoutKind::Image,
    LayoutKind::Popover,
];

fn live(s: &CoreSession) -> Vec<SlotId> {
    let mut ids = Vec::new();
    for slot in 0..crate::slot::SLOT_LIMIT {
        if let Some(Some((generation, _))) = s.layout.rows.rows.get(slot) {
            ids.push(SlotId { slot, generation: *generation });
        }
        if slot > 4096 {
            break;
        }
    }
    ids
}
fn children(s: &CoreSession, p: SlotId) -> Vec<SlotId> {
    let mut out = Vec::new();
    let mut c = s.layout.rows.get(p).and_then(|r| r.first);
    while let Some(id) = c {
        out.push(id);
        c = s.layout.rows.get(id).and_then(|r| r.next);
    }
    out
}

fn script(seed: u64, w: &mut Vec<u64>) {
    let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut s = CoreSession::new(4);
    s.set_layout_driver(Some(Box::new(Driver::default())));
    let sites = sites();
    let turns = 14 + rng.below(10);
    for turn in 0..turns {
        let ids = live(&s);
        let verdict = s.turn(|t| {
            if turn == 0 || ids.is_empty() {
                t.layout_node("root", None, LayoutKind::Container, Constraints::new(6400, 6400), sites[0].clone())?;
            }
            let ops = 1 + rng.below(8);
            let mut fresh = Vec::new();
            for _ in 0..ops {
                let pool: Vec<SlotId> = ids.iter().chain(fresh.iter()).copied().collect();
                if pool.is_empty() {
                    break;
                }
                let id = pool[rng.below(pool.len() as u64) as usize];
                let parent = t.session.layout.rows.get(id).and_then(|r| r.parent);
                let result = match rng.below(16) {
                    0..=4 | 15 => {
                        let kind = KINDS[rng.below(KINDS.len() as u64) as usize];
                        // Mostly a parent that takes the kind; now and then one that refuses it.
                        let mut id = id;
                        for _ in 0..6 {
                            let takes = t.session.layout.rows.get(id).is_some_and(|r| r.kind.accepts_child(kind));
                            if takes || rng.below(16) == 0 {
                                break;
                            }
                            id = pool[rng.below(pool.len() as u64) as usize];
                        }
                        let site = sites[rng.below(sites.len() as u64) as usize].clone();
                        let siblings = children(t.session, id);
                        let before = match rng.below(3) {
                            0 if !siblings.is_empty() => Some(siblings[rng.below(siblings.len() as u64) as usize]),
                            _ => None,
                        };
                        let parent = (rng.below(12) != 0).then_some(id);
                        let space = Constraints::new(3200 + 64 * rng.below(50) as i32, 64 * rng.below(80) as i32);
                        let text = ["ab", "", "c d"][rng.below(3) as usize];
                        t.layout_node_before(text, parent, kind, space, site, before.filter(|_| parent.is_some()))
                            .map(|n| fresh.push(n))
                    }
                    5 | 6 => match parent {
                        Some(_) => t.remove(id),
                        None => Ok(()),
                    },
                    7..=9 => match parent {
                        Some(p) => {
                            let siblings = children(t.session, p);
                            let before = match rng.below(9) {
                                0 | 1 => None,
                                2 => Some(id),
                                _ => Some(siblings[rng.below(siblings.len() as u64) as usize]),
                            };
                            t.stage(|s| {
                                s.layout.place_before(id, p, before, None, &mut s.scratch.journal, &mut s.layout_links.driver)
                            })
                        }
                        None => Ok(()),
                    },
                    10 | 11 => t.set_layout_style(id, sites[rng.below(sites.len() as u64) as usize].clone()),
                    12 => {
                        let on = rng.below(2) == 0;
                        match rng.below(4) {
                            0 => t.text_present(id, on),
                            1 => t.dialog_block(id, on),
                            2 => t.pressable_link(id, on),
                            _ => t.field_multiline(id, on),
                        }
                    }
                    13 if parent.is_some() && rng.below(4) != 0 => Ok(()),
                    13 => t.constrain_root(id, Constraints::new(64 * rng.below(120) as i32, 64 * rng.below(120) as i32)),
                    14 => {
                        let _ = t.into_view(|q| q.layout(id).map(|_| ()));
                        break;
                    }
                    _ => unreachable!(),
                };
                if result.is_err() {
                    break;
                }
            }
            if rng.below(10) == 0 {
                return Err(CoreFault::InvalidPlan);
            }
            Ok(())
        });
        let v = match verdict {
            Ok(()) => 0,
            Err(CoreVerdict::Refused(RefusalCause::Fault(_))) => 1,
            Err(_) => 2,
        };
        let ops = LOG.with(|l| core::mem::take(&mut *l.borrow_mut()));
        w.extend(ops);
        dump(&s, v, w);
    }
}

/// The end of a turn: its verdict, the subscription heads the host holds as
/// (owner, head) pairs (the harness walks each chain), the highest live slot, and two hashes over every live row's
/// state words and the answers of the tree's queries.
fn dump(s: &CoreSession, verdict: u64, w: &mut Vec<u64>) {
    let ids = live(s);
    let mut heads = Vec::new();
    let mut vals = Vec::new();
    for &id in &ids {
        let r = s.layout.rows.get(id).unwrap();
        vals.push(u64::from(id.slot));
        vals.extend([
            u64::from(id.generation) + 1,
            r.kind as u64,
            pack(r.parent),
            pack(r.first),
            pack(r.last),
            pack(r.prev),
            pack(r.next),
            pack(r.inherit_prev),
            pack(r.inherit_next),
            word(r.space.width),
            word(r.space.height),
            word(r.rect.x),
            word(r.rect.y),
            word(r.rect.width),
            word(r.rect.height),
            word(r.baseline),
            u64::from(r.participates),
            0,
        ]);
        // The queries: paragraph, the solver's next sibling from here, container.
        let para = s.layout.paragraph_root(id);
        vals.push(pack(para));
        let mut next = Some(id);
        while let Some(b) = next {
            match s.layout.rows.get(b) {
                Some(row) if row.kind.is_top_layer() || row.kind == LayoutKind::Metadata => next = row.next,
                _ => break,
            }
        }
        vals.push(pack(next));
        vals.push(match s.layout.require_container(id) {
            Ok(()) => 0,
            Err(CoreFault::TypeMismatch) => 8,
            Err(_) => 99,
        });
        if para == Some(id) && r.first.is_some() {
            let mut runs = Vec::new();
            leaves(s, id, &mut runs);
            vals.push(runs.len() as u64);
            vals.extend(runs);
        }
        for &(_, head) in &r.subscribers.0 {
            heads.extend([pack(Some(id)), pack(Some(head))]);
            let mut c = Some(head);
            let mut chain = Vec::new();
            while let Some(x) = c {
                chain.push(pack(Some(x)));
                c = s.layout.rows.get(x).and_then(|r| r.inherit_next);
            }
            vals.push(chain.len() as u64);
            vals.extend(chain);
        }
    }
    let (mut h1, mut h2) = (0u64, 0u64);
    for v in &vals {
        for half in [v & 0xffff_ffff, v >> 32] {
            h1 = (h1 * 1_000_003 + half) % 2_147_483_647;
            h2 = (h2 * 999_983 + half) % 2_147_483_629;
        }
    }
    w.extend([9, verdict, ids.len() as u64, heads.len() as u64, h1, h2, ids.last().map_or(0, |id| u64::from(id.slot)), 0]);
    w.extend(heads);
    if std::env::var_os("K_FULL").is_some() {
        w.push(vals.len() as u64);
        w.extend(vals);
    }
}
/// The paragraph's Text leaves in tree order, as collect_descendant_runs visits them.
fn leaves(s: &CoreSession, slot: SlotId, out: &mut Vec<u64>) {
    let mut cur = s.layout.rows.get(slot).and_then(|r| r.first);
    while let Some(child) = cur {
        let Some(row) = s.layout.rows.get(child) else {
            break;
        };
        if matches!(row.kind, LayoutKind::Text | LayoutKind::AbsentText) {
            if row.first.is_some() {
                leaves(s, child, out);
            } else if row.kind == LayoutKind::Text {
                out.push(pack(Some(child)));
            }
        }
        cur = row.next;
    }
}

pub(crate) fn collect() {
    for (file, range) in [("scripts", 0..40u64), ("scripts_b", 40..80), ("scripts_c", 80..120)] {
        let mut w = Vec::new();
        w.push(range.end - range.start);
        for seed in range {
            script(seed + 1, &mut w);
            w.extend([99, 0, 0, 0, 0, 0, 0, 0]);
        }
        let bytes: Vec<u8> = w.iter().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(std::format!("{file}.bin"), bytes).unwrap();
    }
}

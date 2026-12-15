// Layout baseline: the same program over stock exact-core and over the K adapter.
// Workloads, fixed before measuring:
//   build:   one turn mounts a root, 64 containers and 16 text leaves in each
//            (1,089 boxes); a second turn removes the containers.
//   restyle: a tree of 1,089 boxes; 200 turns each switch the root between two
//            sites that inherit different inputs, so every container re-subscribes
//            and its readers restyle; every turn settles all boxes.
//   churn:   a tree of 1,089 boxes; 400 turns each mount 4 leaves under
//            containers and remove the 4 mounted the turn before.
// Timing rule: one process runs each workload once to warm up, then 15 timed rounds;
// each round times every workload once. Raw nanoseconds per round are printed. A
// digest of every settled rectangle read at the end must match between the builds.
use exact_core::layout_seam::{
    Constraints, DriverStats, LayoutDelta, LayoutDriver, LayoutFlush, LayoutKind, LayoutRetirement, Rect,
    TextSource,
};
use exact_core::style_ir::{ComputedStyle, Selector, StyleIr, StyleOperand, StylePropId, StyleRule, StyleSite, StyleValue};
use exact_core::{CoreFault, CoreSession, SlotId};
use std::{hint::black_box, time::Instant};

#[derive(Default)]
struct Driver {
    staged: Vec<Option<(SlotId, i32)>>,
    committed: Vec<Option<(SlotId, i32)>>,
}
fn height(style: &ComputedStyle) -> i32 {
    match style.height {
        StyleValue::Length(h) => h,
        _ => 1024,
    }
}
impl LayoutDriver for Driver {
    fn retire(self: Box<Self>) -> LayoutRetirement {
        Box::new(|| true)
    }
    fn set_root_font(&mut self, _: exact_core::style_ir::BodyFont) -> Result<bool, CoreFault> {
        Ok(false)
    }
    fn set_text_source(&mut self, _: &TextSource) {}
    fn begin(&mut self) {
        self.staged.clone_from(&self.committed);
    }
    fn commit(&mut self) -> bool {
        self.committed.clone_from(&self.staged);
        true
    }
    fn rollback(&mut self) -> Option<u64> {
        self.staged.clone_from(&self.committed);
        Some(0)
    }
    fn mount(
        &mut self,
        id: SlotId,
        _: Option<SlotId>,
        _: LayoutKind,
        style: &ComputedStyle,
        _: &str,
        _: Option<Constraints>,
    ) -> Result<bool, CoreFault> {
        let at = id.slot as usize;
        if self.staged.len() <= at {
            self.staged.resize(at + 1, None);
        }
        self.staged[at] = Some((id, height(style)));
        Ok(true)
    }
    fn unmount(&mut self, id: SlotId) -> Result<bool, CoreFault> {
        if let Some(e) = self.staged.get_mut(id.slot as usize) {
            *e = None;
        }
        Ok(true)
    }
    fn place_before(&mut self, _: SlotId, _: SlotId, _: Option<SlotId>) -> Result<(), CoreFault> {
        Ok(())
    }
    fn set_style(&mut self, id: SlotId, style: &ComputedStyle) -> Result<(), CoreFault> {
        if let Some(Some(e)) = self.staged.get_mut(id.slot as usize) {
            e.1 = height(style);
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
            for (i, e) in self.staged.iter().enumerate() {
                if let Some((id, h)) = *e {
                    let i = i as i32;
                    emit(LayoutDelta {
                        id,
                        rect: Rect { x: (i % 7) * 64, y: i * 128, width: 6400 - (i % 5) * 64, height: h },
                        baseline: h,
                        first_line: 0,
                        participates: true,
                        interior: None,
                    })?;
                }
            }
            Ok(DriverStats::default())
        })
    }
}

fn site(p: StylePropId, v: StyleValue) -> StyleSite {
    StyleSite::new(
        StyleIr::compile(&[StyleRule {
            selector: Selector::default(),
            specificity: 1,
            order: 0,
            property: p,
            operand: StyleOperand::Value(v),
        }])
        .unwrap(),
    )
}

fn session(n: u64) -> CoreSession {
    let mut s = CoreSession::new(n);
    s.set_layout_driver(Some(Box::new(Driver::default())));
    s
}
/// A root, 64 containers and 16 text leaves in each.
fn tree(s: &mut CoreSession) -> (SlotId, Vec<SlotId>, Vec<SlotId>) {
    s.turn(|t| {
        let root = t.layout_node("r", None, LayoutKind::Container, Constraints::new(6400, 6400), StyleSite::default())?;
        let mut boxes = Vec::new();
        let mut leaves = Vec::new();
        for _ in 0..64 {
            let c = t.layout_node("", Some(root), LayoutKind::Container, Constraints::new(6400, 6400), StyleSite::default())?;
            boxes.push(c);
            for _ in 0..16 {
                leaves.push(t.layout_node("ab", Some(c), LayoutKind::Text, Constraints::new(6400, 6400), StyleSite::default())?);
            }
        }
        Ok((root, boxes, leaves))
    })
    .unwrap()
}
fn digest(s: &mut CoreSession, ids: &[SlotId]) -> i64 {
    let mut d = 0i64;
    for &id in ids {
        let r = s.turn(|t| t.layout_rect(id)).unwrap();
        d = d.wrapping_mul(31).wrapping_add(i64::from(r.x) ^ i64::from(r.y) << 8 ^ i64::from(r.height) << 16);
    }
    d
}

fn build() -> i64 {
    let mut s = session(1);
    let (root, boxes, _) = tree(&mut s);
    s.turn(|t| {
        for &c in &boxes {
            t.remove(c)?;
        }
        Ok(())
    })
    .unwrap();
    digest(&mut s, &[root])
}
fn restyle() -> i64 {
    let mut s = session(2);
    let (root, boxes, leaves) = tree(&mut s);
    let sites = [site(StylePropId::COLOR, StyleValue::Color(7)), site(StylePropId::FONT_SIZE, StyleValue::Length(1280))];
    for k in 0..200 {
        s.turn(|t| t.set_layout_style(root, sites[k % 2].clone())).unwrap();
    }
    digest(&mut s, &[boxes[3], leaves[17], leaves[1000]])
}
fn churn() -> i64 {
    let mut s = session(3);
    let (root, boxes, _) = tree(&mut s);
    let mut last: Vec<SlotId> = Vec::new();
    for k in 0..400usize {
        last = s
            .turn(|t| {
                for &id in &last {
                    t.remove(id)?;
                }
                let mut fresh = Vec::new();
                for j in 0..4 {
                    let c = boxes[(k * 4 + j) * 7 % 64];
                    fresh.push(t.layout_node("x", Some(c), LayoutKind::Text, Constraints::new(6400, 6400), StyleSite::default())?);
                }
                Ok(fresh)
            })
            .unwrap();
    }
    digest(&mut s, &[root, boxes[0], last[0]])
}

fn main() {
    let work: [(&str, fn() -> i64); 3] = [("build", build), ("restyle", restyle), ("churn", churn)];
    for (name, f) in work {
        println!("digest,{name},{}", black_box(f()));
    }
    println!("round,workload,ns");
    for round in 0..15 {
        for (name, f) in work {
            let start = Instant::now();
            black_box(f());
            println!("{round},{name},{}", start.elapsed().as_nanos());
        }
    }
}

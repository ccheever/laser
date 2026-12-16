//! Compare the exact argument lists passed to Reads::of_codes. Only the
//! settled instance iterator is synthetic. Plan rows and decoding are real.
#![allow(dead_code)]
use exact_plan::{asm::Asm, builder::PlanBuilder, *};
#[path = "adapter/mod.rs"]
mod adapter;
mod web_projection_adapter {
    use std::sync::atomic::{AtomicBool, Ordering};
    pub static CAPTURE: AtomicBool = AtomicBool::new(false);
    pub fn painted(
        sites: &[u32],
        steps: &[u64],
        nodes: &[u32],
        regions: &[u32],
        arms: &[u32],
        bindings: &[u32],
        handlers: &[u32],
        actions: &[u32],
        data: &[u8],
        derives: &[u64],
        args: &[u64],
        slots: &[u64],
        pages: &[u64],
        resources: &[u32],
    ) -> Result<Vec<u32>, i64> {
        let words = crate::adapter::painted(
            sites, steps, nodes, regions, arms, bindings, handlers, actions, data, derives, args,
            slots, pages, resources,
        )?;
        if CAPTURE.load(Ordering::Relaxed) {
            // The outer assertion checks every returned word against stock.
            println!("[{sites:?},{steps:?},{nodes:?},{regions:?},{arms:?},{bindings:?},{handlers:?},{actions:?},{data:?},{derives:?},{args:?},{slots:?},{pages:?},{resources:?},{words:?}]");
        }
        Ok(words)
    }
}
#[path = "../../shared/adapter/plan_view.rs"]
mod projection_plan_view;
mod plan {
    pub use exact_plan::Plan;
}
mod active {
    use exact_plan::Plan;
    use std::collections::BTreeSet;
    include!(concat!(env!("TMPDIR"), "/walk_ref.rs"));
}
include!(concat!(env!("TMPDIR"), "/viewport_ref.rs"));

#[derive(Clone, Copy)]
enum SsrInstanceStep {
    Row {
        region: RegionsId,
    },
    Arm {
        region: RegionsId,
        arm: Option<usize>,
    },
}
struct Snapshot {
    sites: Vec<((), NodesId, Vec<SsrInstanceStep>)>,
    active: Vec<(RegionsId, usize, ())>,
}
impl Snapshot {
    fn view_sites_all(&self) -> impl Iterator<Item = ((), NodesId, Vec<SsrInstanceStep>)> + '_ {
        self.sites.iter().cloned()
    }
    fn active_regions(&self) -> &[(RegionsId, usize, ())] {
        &self.active
    }
}
fn rust(plan: &Plan, runner: &Snapshot) -> (Vec<Code>, Vec<HandlersId>) {
    include!(concat!(env!("TMPDIR"), "/painted_ref.rs"))
}
fn laser(plan: &Plan, runner: &Snapshot) -> (Vec<Code>, Vec<HandlersId>) {
    include!("adapter/painted.rs")
}
fn fixture(seed: u32) -> PlanBuilder {
    let mut b = PlanBuilder::default();
    let ty = TypesId(0);
    let mut expr = Vec::new();
    for flag in [false, true] {
        let mut a = Asm::new();
        a.bool(flag);
        expr.push(b.code(a));
    }
    for i in 0..4 {
        let init = expr[if i == 0 { 0 } else { i + 1 }];
        let id = b.slot(&format!("s{i}"), ty, init);
        let mut a = Asm::new();
        a.load_slot(id);
        expr.push(b.code(a));
    }
    let derive = b.derive("derived", ty, expr[5]);
    let mut a = Asm::new();
    a.load_derive(derive);
    expr.push(b.code(a));
    for i in 0..2 {
        let id = b.resource(&format!("r{i}"), "source", &expr[2..=2 + i], ty, None);
        if seed & 1 != 0 {
            b.set_resource_gate(id, expr[6 + i]);
        }
        if seed & 2 != 0 {
            b.set_resource_each(id, expr[3], expr[1]);
        }
        if seed & 4 != 0 {
            b.resource_pages(id, ty, expr[4], expr[2], 3);
        }
        let mut a = Asm::new();
        a.load_resource(id);
        expr.push(b.code(a));
    }
    let pick = |n: u32| expr[(seed.rotate_left(n) % expr.len() as u32) as usize];
    let action = b.action("click", &[], &[], pick(9));
    for site in 0..5u32 {
        let props = [pick(site), pick(site + 8)].map(|expr| BindingsRow {
            kind: BindingKind::Prop,
            id: 0,
            expr,
            written: true,
        });
        let args = [pick(site + 2), pick(site + 5)];
        let handlers = [
            (EventKind::Press, action, &args[..]),
            (EventKind::Change, action, &args[..0]),
        ];
        let n = (seed.rotate_left(site) % 3) as usize;
        let m = if seed == u32::MAX {
            2
        } else {
            (seed.rotate_left(site + 14) % 3) as usize
        };
        b.node(0, None, None, site, &props[..n], &handlers[..m], None);
    }
    let (_, arms) = b.region(RegionKind::When, None, None, 5, pick(18), pick(19), 2);
    b.region(
        RegionKind::Each,
        Some(NodesId(1)),
        None,
        0,
        expr[8],
        pick(20),
        1,
    );
    b.region(
        RegionKind::Each,
        None,
        Some(arms[(seed & 1) as usize]),
        0,
        pick(11),
        pick(17),
        1,
    );
    b.region(
        RegionKind::Each,
        Some(NodesId(4)),
        None,
        0,
        pick(4),
        pick(13),
        0,
    );
    b
}
fn snapshot(seed: u32) -> Snapshot {
    let mut s = Snapshot {
        sites: vec![],
        active: vec![],
    };
    for i in 0..(seed % 10) {
        let r = seed.rotate_left(i * 3);
        let region = RegionsId((r >> 6) % 4);
        let arm = match (r >> 3) % 5 {
            0 => None,
            1 => Some(1usize << 32),
            n => Some((n - 2) as usize),
        };
        let step = if r & 1 == 0 {
            SsrInstanceStep::Row { region }
        } else {
            SsrInstanceStep::Arm { region, arm }
        };
        s.sites.push(((), NodesId((r >> 8) % 5), vec![step]));
    }
    for i in 0..((seed >> 6) % 4) {
        let r = seed.rotate_left(i * 7);
        s.active
            .push((RegionsId((r >> 12) % 4), ((r >> 20) % 3) as usize, ()));
    }
    s
}
fn main() {
    let mut state = 0x8123afed_u32;
    let mut cases = 0;
    let capture = std::env::args().nth(1).as_deref() == Some("vectors");
    web_projection_adapter::CAPTURE.store(capture, std::sync::atomic::Ordering::Relaxed);
    for i in 0..if capture { 8 } else { 1000 } {
        let b = fixture(if i == 0 { u32::MAX } else { state });
        for _ in 0..if capture { 4 } else { 1000 } {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let s = snapshot(state);
            let expected = rust(b.plan(), &s);
            let actual = laser(b.plan(), &s);
            assert_eq!(expected, actual, "plan {i}, snapshot {state}");
            cases += 1;
        }
    }
    if !capture {
        println!("{cases}");
    }
}

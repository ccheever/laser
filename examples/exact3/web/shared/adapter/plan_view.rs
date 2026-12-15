//! The host side of shared/plan_view.lsrk: fill web's flat plan tables
//! from `exact_plan::Plan`. This converts the plan crate's rows (NEEDS.md)
//! and decides nothing; every query over the tables is K. Include it with
//! `#[path = ".../shared/adapter/plan_view.rs"] mod plan_view;`.
#![allow(dead_code)]

/// The absent reference, PLAN_NONE.
pub const NONE: u32 = u32::MAX;

/// The tables in shared/plan_view.lsrk's layout.
#[derive(Default, Clone)]
pub struct View {
    pub nodes: Vec<u32>,
    pub regions: Vec<u32>,
    pub arms: Vec<u32>,
    pub bindings: Vec<u32>,
    pub handlers: Vec<u32>,
    pub actions: Vec<u32>,
    pub strs: Vec<u32>,
    pub text: Vec<u8>,
}

fn opt(x: Option<u32>) -> u32 {
    x.unwrap_or(NONE)
}

pub fn view(plan: &exact_plan::Plan) -> View {
    let mut v = View::default();
    for n in plan.nodes.iter() {
        v.nodes.extend([
            n.node_type as u32,
            opt(n.parent.map(|p| p.0)),
            opt(n.arm.map(|a| a.0)),
            n.order,
            n.bindings.start,
            n.bindings.len,
            n.handlers.start,
            n.handlers.len,
        ]);
    }
    for r in plan.regions.iter() {
        v.regions.extend([
            r.kind as u32,
            opt(r.parent.map(|p| p.0)),
            opt(r.arm.map(|a| a.0)),
            r.order,
            r.subject.offset,
            r.subject.len,
            r.key.offset,
            r.key.len,
            r.arms.start,
            r.arms.len,
        ]);
    }
    v.arms.extend(plan.arms.iter().map(|a| a.region.0));
    for b in plan.bindings.iter() {
        v.bindings.extend([b.kind as u32, b.id as u32, b.expr.offset, b.expr.len, b.written as u32]);
    }
    for h in plan.handlers.iter() {
        v.handlers.extend([h.event as u32, h.action.0, h.args.start, h.args.len]);
    }
    for a in plan.actions.iter() {
        v.actions.extend([a.name.0, a.params.start, a.params.len, a.body.offset, a.body.len]);
    }
    for s in plan.strings.iter() {
        let at = v.text.len() as u32;
        v.text.extend(s.as_bytes());
        v.strs.extend([at, s.len() as u32]);
    }
    v
}

/// Each region's baked arm ordinal (web's Plan::baked_arms), or NONE.
pub fn baked(regions: usize, arms: impl IntoIterator<Item = (usize, usize)>) -> Vec<u32> {
    let mut out = vec![NONE; regions];
    for (region, ordinal) in arms {
        out[region] = ordinal as u32;
    }
    out
}

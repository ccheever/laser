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

/// Code spans packed as active/walk.lsrk reads them: offset << 32 | length.
pub fn pack(c: exact_plan::Code) -> u64 {
    (u64::from(c.offset) << 32) | u64::from(c.len)
}

/// The tables active/walk.lsrk's web_active_resource_inputs and
/// web_active_walk read, besides the code pool (`plan.code`) and the roots.
#[derive(Default, Clone)]
pub struct Code {
    /// Each derive's body.
    pub derives: Vec<u64>,
    /// Each argument's expression.
    pub args: Vec<u64>,
    /// 3 words per resource page row: resource name string, query key
    /// expression, next expression.
    pub pages: Vec<u64>,
    /// 7 words per resource: name string, then start and length of its
    /// args, gate and each argument ranges.
    pub resources: Vec<u32>,
    /// Each slot's initializer.
    pub init: Vec<u64>,
    /// The router slot plus one, or 0.
    pub router: u32,
}

pub fn code(plan: &exact_plan::Plan) -> Code {
    let mut c = Code {
        derives: plan.derives.iter().map(|d| pack(d.body)).collect(),
        args: plan.args.iter().map(|a| pack(a.expr)).collect(),
        init: plan.slots.iter().map(|s| pack(s.init)).collect(),
        router: plan.router.map_or(0, |s| s.0 + 1),
        ..Code::default()
    };
    for p in plan.resource_pages.iter() {
        c.pages.extend([
            u64::from(plan.resources[p.resource.0 as usize].name.0),
            pack(p.query_key_expr),
            pack(p.next_expr),
        ]);
    }
    for r in plan.resources.iter() {
        c.resources.extend([
            r.name.0,
            r.args.start,
            r.args.len,
            r.gate.start,
            r.gate.len,
            r.each.start,
            r.each.len,
        ]);
    }
    c
}

/// Plan view version 2 (shared/plan_view_more.lsrk): the further plan
/// columns, in that file's layout. `route_arm` is web's Plan::route_arm per
/// region; fill it with `baked(regions, arms)` from web's plan, as for
/// baked arms.
#[derive(Default, Clone)]
pub struct More {
    pub surface: Vec<u32>,
    pub surfaces: Vec<u32>,
    pub surface_args: Vec<u32>,
    pub routes: Vec<u32>,
    pub derives: Vec<u32>,
    pub timers: Vec<u32>,
    pub uses: Vec<u32>,
    pub use_frames: Vec<u32>,
    pub use_actions: Vec<u32>,
    pub mutations: Vec<u32>,
}

pub fn more(plan: &exact_plan::Plan) -> More {
    let mut m = More::default();
    m.surface.extend(plan.nodes.iter().map(|n| opt(n.surface.map(|s| s.0))));
    for s in plan.surfaces.iter() {
        m.surfaces.extend([s.mode as u32, s.name.0, s.args.start, s.args.len]);
    }
    for a in plan.surface_args.iter() {
        m.surface_args.extend([a.name.0, a.expr.offset, a.expr.len]);
    }
    for r in plan.routes.iter() {
        m.routes.extend([
            r.name.0,
            r.pattern.0,
            opt(r.parent.map(|p| p.0)),
            r.tab as u32,
            r.notfound as u32,
            r.render as u32,
            r.activate as u32,
            r.paint as u32,
        ]);
    }
    for d in plan.derives.iter() {
        m.derives.extend([opt(d.owner.map(|a| a.0)), d.unsettled as u32]);
    }
    for t in plan.timers.iter() {
        m.timers.extend([
            t.action.0,
            t.gated as u32,
            t.gate.offset,
            t.gate.len,
            t.keyed as u32,
            t.key.offset,
            t.key.len,
        ]);
    }
    for u in plan.component_uses.iter() {
        m.uses.extend([
            u.def.0,
            opt(u.parent.map(|p| p.0)),
            opt(u.arm.map(|a| a.0)),
            u.order,
            u.args.start,
            u.args.len,
        ]);
    }
    for f in plan.component_use_frames.iter() {
        m.use_frames.extend([
            f.use_id.0,
            f.action_args.start,
            f.action_args.len,
            opt(f.slot_arm.map(|a| a.0)),
        ]);
    }
    for a in plan.component_use_actions.iter() {
        m.use_actions.extend([a.target.0, a.curried.start, a.curried.len]);
    }
    for x in plan.mutations.iter() {
        m.mutations.extend([
            x.slot.0,
            opt(x.then.map(|a| a.0)),
            x.refreshes.start,
            x.refreshes.len,
            x.mode as u32,
        ]);
    }
    m
}

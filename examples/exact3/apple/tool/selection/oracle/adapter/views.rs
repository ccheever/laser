// Copy only storage representations. No selection decisions cross this bridge.
use exact_plan::Plan;

pub struct Views {
    pub nodes: Vec<u8>,
    pub bindings: Vec<u8>,
    pub events: Vec<u8>,
    pub text: Vec<u8>,
    pub spans: Vec<u8>,
    pub derives: Vec<u32>,
}

pub fn project(p: &Plan) -> Views {
    let mut nodes = Vec::new();
    for n in p.nodes.iter() {
        nodes.push(n.node_type);
        for v in [n.parent.map(|i| i.0).unwrap_or(u32::MAX), n.arm.map(|i| i.0).unwrap_or(u32::MAX),
                  n.order, n.bindings.start, n.bindings.len, n.handlers.start, n.handlers.len,
                  n.surface.map(|i| i.0).unwrap_or(u32::MAX)] {
            nodes.extend(v.to_le_bytes());
        }
    }
    let mut bindings = Vec::new();
    for b in p.bindings.iter() {
        bindings.push(b.kind as u8);
        bindings.extend(b.id.to_le_bytes());
        bindings.extend(b.expr.offset.to_le_bytes());
        bindings.extend(b.expr.len.to_le_bytes());
        bindings.push(u8::from(b.written));
    }
    let events = p.handlers.iter().map(|h| h.event as u8).collect::<Vec<_>>();
    let mut text = Vec::new();
    let mut spans = Vec::new();
    for s in p.strings.iter() {
        spans.extend((text.len() as u32).to_le_bytes());
        spans.extend((s.len() as u32).to_le_bytes());
        text.extend_from_slice(s.as_bytes());
    }
    let derives = p.derives.iter().flat_map(|d| [d.body.offset, d.body.len,
        d.owner.map(|x| x.0).unwrap_or(u32::MAX), d.unsettled as u32, d.ty.0]).collect::<Vec<_>>();
    Views { nodes, bindings, events, text, spans, derives }
}

// cp_ancestor_nodes consumes these tables. Preserve the source plan's
// indices and row strides. Leave the unconsumed site columns at zero.
pub fn sites(p: &Plan) -> Vec<u32> {
    fn table(out: &mut Vec<u32>, at: usize, count: usize) {
        out[at] = count.try_into().unwrap();
        out[at + 1] = out.len().try_into().unwrap();
    }
    let mut out = vec![0; 26];
    let none = u32::MAX;
    table(&mut out, 0, p.nodes.len());
    for n in p.nodes.iter() {
        out.extend([n.parent.map_or(none, |i| i.0), n.arm.map_or(none, |i| i.0),
                    n.node_type as u32, 0, 0, 0, 0, 0, 0, 0]);
    }
    table(&mut out, 4, p.arms.len());
    out.extend(p.arms.iter().map(|a| a.region.0));
    table(&mut out, 6, p.regions.len());
    for r in &p.regions {
        out.extend([r.parent.map_or(none, |i| i.0), r.arm.map_or(none, |i| i.0), r.kind as u32]);
    }
    table(&mut out, 8, p.component_defs.len());
    out.extend(p.component_defs.iter().map(|d| d.arm.0));
    table(&mut out, 10, p.component_uses.len());
    for u in &p.component_uses {
        out.extend([u.parent.map_or(none, |i| i.0), u.arm.map_or(none, |i| i.0), u.def.0]);
    }
    table(&mut out, 12, p.component_use_frames.len());
    for f in &p.component_use_frames {
        out.extend([f.slot_arm.map_or(none, |i| i.0), f.use_id.0]);
    }
    table(&mut out, 14, p.component_slots.len());
    for s in &p.component_slots {
        out.extend([s.parent.map_or(none, |i| i.0), s.arm.map_or(none, |i| i.0), s.def.0]);
    }
    out
}

// exact-core-link's display projection. The pool contains UTF-8 strings
// followed by the original instructions. Keep all binding rows and their
// byte ranges, including rows hidden by later writes.
pub fn display(p: &Plan) -> (Vec<u32>, Vec<u8>) {
    let mut rows = vec![p.strings.len() as u32, p.nodes.len() as u32, 0];
    let mut pool = Vec::new();
    for word in p.strings.iter() {
        pool.extend_from_slice(word.as_bytes());
        rows.push(pool.len().try_into().unwrap());
    }
    let pc: u32 = pool.len().try_into().unwrap();
    pool.extend_from_slice(&p.code);
    for node in p.nodes.iter() {
        rows.extend([node.node_type as u32, 0, node.bindings.len]);
        for id in node.bindings.iter() {
            let b = p.binding(id);
            let start = pc.checked_add(b.expr.offset).unwrap();
            rows.extend([b.kind as u32, b.id as u32, start, start.checked_add(b.expr.len).unwrap()]);
        }
    }
    (rows, pool)
}

pub struct LinkView {
    pub meta: [u32; 12],
    pub sources: Vec<u32>,
    pub resources: Vec<u32>,
    pub slots: Vec<u32>,
    pub units: Vec<u32>,
}

pub fn links(p: &Plan, each_unit: impl FnOnce(&mut dyn FnMut(exact_plan::Code))) -> LinkView {
    let meta = [p.format.is_some() as u32, p.router.is_some() as u32,
                p.sequences.len() as u32, p.fetches.len() as u32, p.mutations.len() as u32,
                p.keyframes.len() as u32, p.component_defs.len() as u32, p.route_params.len() as u32,
                p.redirects.len() as u32, p.route_guards.len() as u32, p.route_splits.len() as u32,
                p.route_windows.len() as u32];
    let sources = p.sources.iter().map(|s| s.name.0).collect();
    let resources = p.resources.iter().map(|r| r.source.0).collect();
    let slots = p.slots.iter().flat_map(|s| [s.persist as u32, s.owner.map_or(u32::MAX, |a| a.0)]).collect();
    let mut units = Vec::new();
    each_unit(&mut |c| units.extend([c.offset, c.len]));
    LinkView { meta, sources, resources, slots, units }
}

// The projection keeps field names in plan order, including non-viewport
// types. Selection of resources, type kinds and individual names is in K.
pub fn resources(p: &Plan) -> (Vec<u32>, Vec<u32>) {
    let mut rows = Vec::new();
    let mut fields = Vec::new();
    for resource in p.resources.iter() {
        let ty = p.type_(resource.ty);
        rows.extend([resource.source.0, ty.kind as u32, fields.len().try_into().unwrap(), ty.fields.len]);
        fields.extend(ty.fields.iter().map(|id| p.field(id).name.0));
    }
    (rows, fields)
}

pub fn headers(p: &Plan) -> Vec<u32> {
    let mut out = Vec::new();
    for fetch in p.fetches.iter() {
        for index in fetch.headers.iter() {
            let pair = &p.fetch_parts[index.0 as usize];
            out.extend([pair.name.0, pair.value.0]);
        }
    }
    out
}

pub mod bytecode {
    extern crate alloc;
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/at_core_tables.in"));
}

// Preserve every edge, including absent ones. The stamp provider
// consumes a compact parent column and a separate boundary column.
pub fn vector_edges(plan: &Plan) -> (Vec<u32>, Vec<u32>) {
    let id = |p: Option<exact_plan::NodesId>| p.map_or(u32::MAX, |i| i.0);
    let parents = plan.nodes.iter().map(|n| id(n.parent)).collect();
    let edges = plan.regions.iter().map(|r| id(r.parent))
        .chain(plan.component_uses.iter().map(|u| id(u.parent)))
        .chain(plan.component_slots.iter().map(|s| id(s.parent))).collect();
    (parents, edges)
}

// The upstream vector port does not yet expose the complete lowerer.
// Only its accepted root column crosses this interface.
pub fn lowered(plan: &Plan) -> Vec<u32> {
    exact_vector::lower::lower_plan(plan, None).0.into_iter().map(|r| r.site).collect()
}

// The independent catalogue, metric, theme and presentation providers.
// No combined UIKit answer crosses this interface.
pub fn stamp_inputs(p:&Plan,jobs:&[u32])->(Vec<u8>,Vec<u8>) {
    use exact_schema::{metrics, MetricValue};
    use exact_core_plan::presentation;
    let providers=jobs.chunks_exact(3).map(|j|{
        let b=p.bindings.get(j[1] as usize).unwrap();
        let id=b.id as u32;
        let (_,basic,heading,_)=exact_scene_images::uikit_style(id).unwrap();
        let scene=exact_scene::uikit_style(id).is_some_and(|r|r.1);
        u8::from(basic) | u8::from(heading)<<1 | u8::from(scene)<<2 |
            u8::from(presentation::carries(p,&b))<<3 |
            u8::from(presentation::planar_rotation(p,&b).is_some())<<4
    }).collect();
    let words=p.strings.iter().map(|s|{
        let fixed=exact_core_plan::theme_fixed_literal(p,s).is_some();
        let unset=metrics::named(s).is_some_and(|m|matches!(
            metrics::value(m,metrics::Column::Web),MetricValue::Text("unset")));
        u8::from(fixed) | u8::from(unset)<<1
    }).collect();
    (providers,words)
}

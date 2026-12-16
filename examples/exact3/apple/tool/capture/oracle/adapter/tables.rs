use alloc::{vec, vec::Vec};
// A flat loan of the read-only plan columns used by this group. Keep row
// ranges, option sentinels and wire tags intact. No decoded instructions.
use exact_plan::*;
pub struct Tables {
    pub p: Vec<u32>,
    pub text: Vec<u8>,
}
fn binding_row(b: &BindingsRow) -> [u32; 5] {
    [
        b.kind as u32,
        b.id as u32,
        b.expr.offset,
        b.expr.len,
        b.written as u32,
    ]
}
fn module_row(m: &ModulesRow) -> [u32; 7] {
    [
        m.source.0,
        m.extension.0,
        m.package.0,
        m.declared.0,
        m.send as u32,
        m.live as u32,
        m.request.0,
    ]
}
const NIL: u32 = u32::MAX;
impl Tables {
    pub fn new(plan: &Plan) -> Self {
        let mut p = vec![0; 64];
        let mut text = Vec::new();
        p[32] = plan.router.map_or(NIL, |v| v.0);
        p[33] = plan.locale.map_or(NIL, |v| v.0);
        p[34] = plan.format.map_or(NIL, |v| v.0);
        p[35] = plan.regions.len() as u32;
        p[36] = plan.views.len() as u32;
        p[37] = plan.hatches.len() as u32;
        p[38] = plan.surface.len() as u32;
        text.extend_from_slice(plan.surface.as_bytes());
        p[0] = p.len() as u32;
        for s in plan.strings.iter() {
            p.extend([text.len() as u32, s.len() as u32]);
            text.extend_from_slice(s.as_bytes());
        }
        p[1] = p.len() as u32;
        for d in plan.derives.iter() {
            p.extend([
                d.body.offset,
                d.body.len,
                d.owner.map_or(NIL, |v| v.0),
                d.unsettled as u32,
                d.ty.0,
            ]);
        }
        p[2] = p.len() as u32;
        for s in plan.slots.iter() {
            p.extend([
                s.init.offset,
                s.init.len,
                s.owner.map_or(NIL, |v| v.0),
                s.late as u32,
                s.persist as u32,
                s.ty.0,
            ]);
        }
        p[3] = p.len() as u32;
        for t in plan.types.iter() {
            p.extend([
                t.kind as u32,
                t.elem.map_or(NIL, |e| e.0),
                t.fields.start,
                t.fields.len,
            ]);
        }
        p[4] = p.len() as u32;
        for f in plan.fields.iter() {
            p.extend([f.name.0, f.ty.0]);
        }
        p[5] = p.len() as u32;
        for b in plan.bindings.iter() {
            p.extend(binding_row(&b));
        }
        p[6] = p.len() as u32;
        for a in plan.actions.iter() {
            p.extend([a.body.offset, a.body.len, a.writes.start, a.writes.len]);
        }
        p[7] = p.len() as u32;
        for v in plan.writes.iter() {
            p.push(v.slot.0);
        }
        p[8] = p.len() as u32;
        for r in plan.resources.iter() {
            p.extend([
                r.name.0,
                r.source.0,
                r.reader as u32,
                r.each.start,
                r.each.len,
                r.args.start,
                r.args.len,
                r.gate.start,
                r.gate.len,
            ]);
        }
        p[9] = p.len() as u32;
        for a in plan.args.iter() {
            p.extend([a.expr.offset, a.expr.len]);
        }
        p[10] = p.len() as u32;
        for r in plan.resource_pages.iter() {
            p.extend([
                r.resource.0,
                r.query_key_expr.offset,
                r.query_key_expr.len,
                r.next_expr.offset,
                r.next_expr.len,
            ]);
        }
        p[11] = p.len() as u32;
        for m in plan.mutations.iter() {
            p.extend([m.slot.0, m.then.map_or(NIL, |a| a.0), m.mode as u32]);
        }
        p[12] = p.len() as u32;
        for n in plan.nodes.iter() {
            p.extend([
                n.arm.map_or(NIL, |a| a.0),
                n.bindings.start,
                n.bindings.len,
                n.handlers.start,
                n.handlers.len,
            ]);
        }
        p[13] = p.len() as u32;
        for h in plan.handlers.iter() {
            p.extend([h.action.0, h.event as u32]);
        }
        p[14] = p.len() as u32;
        for a in plan.component_use_actions.iter() {
            p.push(a.target.0);
        }
        p[15] = p.len() as u32;
        for e in plan.module_events.iter() {
            p.push(e.action.0);
        }
        p[16] = p.len() as u32;
        for t in plan.timers.iter() {
            p.push(t.action.0);
        }
        p[17] = p.len() as u32;
        for t in plan.tools.iter() {
            p.push(t.action.0);
        }
        p[18] = p.len() as u32;
        for s in plan.sequences.iter() {
            p.push(s.ended.map_or(NIL, |a| a.0));
        }
        p[19] = p.len() as u32;
        for s in plan.sources.iter() {
            p.extend([s.name.0, s.params.start, s.params.len, s.ty.0]);
        }
        p[20] = p.len() as u32;
        for s in plan.source_params.iter() {
            p.push(s.ty.0);
        }
        p[21] = p.len() as u32;
        for m in plan.modules.iter() {
            p.extend(module_row(m));
        }
        p[22] = p.len() as u32;
        for f in plan.fetches.iter() {
            p.push(f.source.0);
        }
        p[23] = p.len() as u32;
        for r in plan.route_guards.iter() {
            p.push(r.hold_slot.map_or(NIL, |v| v.0));
        }
        p[24] = p.len() as u32;
        for d in plan.component_defs.iter() {
            p.extend([d.props.start, d.props.len]);
        }
        p[25] = p.len() as u32;
        for t in plan.theme.iter() {
            p.push(t.name.0);
        }
        p[26] = p.len() as u32;
        plan.each_code(&mut |c| p.extend([c.offset, c.len]));
        p[27] = p.len() as u32;
        Self { p, text }
    }
    pub fn binding(&mut self, b: &BindingsRow) {
        self.p[40..45].copy_from_slice(&binding_row(b));
    }
    pub fn module(&mut self, m: &ModulesRow) {
        self.p[45..52].copy_from_slice(&module_row(m));
    }
    pub fn node(&mut self, n: &NodesRow) {
        self.p[52..56].copy_from_slice(&[
            n.bindings.start,
            n.bindings.len,
            n.handlers.start,
            n.handlers.len,
        ]);
    }
    pub fn name(&mut self, s: &str) {
        self.p[56] = self.text.len() as u32;
        self.p[57] = s.len() as u32;
        self.text.extend_from_slice(s.as_bytes());
    }
    pub fn codes(&mut self, codes: impl Iterator<Item = Code>) {
        for c in codes {
            self.p.extend([c.offset, c.len]);
        }
    }
}

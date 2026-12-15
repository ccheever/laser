// Adapt immutable plan tables and replies from the bytecode, style and
// region modules. Keep overlapping binding spans and unused rows intact.
use crate::code::{ExpressionError, Scan, Value};
use exact_plan::{BindingsRow, NodesRow, Opcode, Plan, SlotsId, StrId};
pub const NONE: u32 = u32::MAX;

pub fn key(b: &BindingsRow) -> u32 {
    ((b.kind as u32) << 16) | u32::from(b.id)
}

pub struct Facts<'p> {
    pub data: Vec<u32>,
    pub code: &'p [u8],
}

fn len(n: usize) -> u32 {
    n.try_into().expect("plan table size")
}

fn table(data: &mut Vec<u32>, index: usize, n: usize) {
    data[index] = len(n);
    data[index + 1] = len(data.len());
}

impl<'p> Facts<'p> {
    pub fn new(
        p: &'p Plan,
        extra: Option<NodesRow>,
        children: &[usize],
        plain: Option<NodesRow>,
        domains: bool,
    ) -> Self {
        let mut d = vec![0; 26];
        d[22] = (p.surface == "terminal") as u32;
        d[23] = len(p.strings.len());
        d[24] = p.route_hold_slot().map_or(NONE, |x| x.0);
        d[25] = crate::IMAGE_NODES as u32;
        table(&mut d, 0, p.nodes.len() + usize::from(extra.is_some()));
        let span = exact_core_regions::template::interval(p);
        for (i, n) in p.nodes.iter().chain(extra).enumerate() {
            d.extend([
                n.parent.map_or(NONE, |x| x.0),
                n.arm.map_or(NONE, |x| x.0),
                u32::from(n.node_type),
                n.bindings.start,
                n.bindings.len,
                n.handlers.start,
                n.handlers.len,
                crate::regions::in_forest(p, span, n) as u32,
                children.get(i).is_some_and(|x| *x != 0) as u32,
                0, // filled from display completions by cp_sites_promote
            ]);
        }
        table(&mut d, 2, p.bindings.len());
        Self::bindings(&mut d, p, p.bindings.iter(), plain, domains);
        table(&mut d, 4, p.arms.len());
        for a in &p.arms {
            d.push(a.region.0);
        }
        table(&mut d, 6, p.regions.len());
        for r in &p.regions {
            d.extend([
                r.parent.map_or(NONE, |x| x.0),
                r.arm.map_or(NONE, |x| x.0),
                r.kind as u32,
            ]);
        }
        table(&mut d, 8, p.component_defs.len());
        for def in &p.component_defs {
            d.push(def.arm.0);
        }
        table(&mut d, 10, p.component_uses.len());
        for u in &p.component_uses {
            d.extend([
                u.parent.map_or(NONE, |x| x.0),
                u.arm.map_or(NONE, |x| x.0),
                u.def.0,
            ]);
        }
        table(&mut d, 12, p.component_use_frames.len());
        for f in &p.component_use_frames {
            d.extend([f.slot_arm.map_or(NONE, |x| x.0), f.use_id.0]);
        }
        table(&mut d, 14, p.component_slots.len());
        for s in &p.component_slots {
            d.extend([
                s.parent.map_or(NONE, |x| x.0),
                s.arm.map_or(NONE, |x| x.0),
                s.def.0,
            ]);
        }
        table(&mut d, 16, p.handlers.len());
        for h in p.handlers.iter() {
            d.push(h.event as u32);
        }
        table(&mut d, 18, p.routes.len());
        for r in &p.routes {
            d.push(r.tab as u32);
        }
        table(&mut d, 20, p.slots.len());
        for s in &p.slots {
            d.push(u32::from(s.owner.is_some()) + 2 * u32::from(s.late));
        }
        Self {
            data: d,
            code: &p.code,
        }
    }

    pub(super) fn bindings(
        d: &mut Vec<u32>,
        p: &Plan,
        rows: impl Iterator<Item = BindingsRow>,
        plain: Option<NodesRow>,
        domains: bool,
    ) {
        let themed = |s: &str| crate::theme::any_token(p, s).is_some() as u32;
        for b in rows {
            let code = p.code(b.expr);
            let id = crate::direct(code, Opcode::Str);
            let (w, t) = id.map_or((0, 0), |id| {
                let s = p.str(StrId(id));
                (super::word(s), themed(s))
            });
            let (kind, bits) = match Scan::default().literal(code) {
                Ok(Value::Number(x)) => (2, x.to_bits()),
                Ok(Value::Bool(x)) => (3 + u32::from(x), 0),
                Ok(Value::Str(_)) => (5, 0),
                Err(ExpressionError::Shape) => (0, 0),
                Err(ExpressionError::Opcode(_)) => (1, 0),
            };
            let mut choice = [0; 2];
            let mut values = 0;
            let mut slot = 0;
            if domains {
                if let Some(arms) = crate::code::string_choice(p, &b) {
                    choice = arms.map(|(_, s)| super::word(s) + 256 * themed(s));
                }
                if let Some(id) = crate::code::value_expr(p, &b)
                    .and_then(|expr| crate::direct(p.code(expr), Opcode::LoadSlot))
                    .map(SlotsId)
                {
                    slot = u32::from(crate::code::external_slot(p, id))
                        | (u32::from(p.route_hold_slot() == Some(id)) << 1);
                }
                let mut tokens = Vec::new();
                let closed = crate::code::closed_values(p, &b, |v| {
                    tokens.push(v.as_str().map_or(0, themed));
                    Some(())
                });
                values = super::domain(closed.is_some(), &tokens);
            }
            d.extend([
                key(&b),
                b.written as u32,
                id.unwrap_or(NONE),
                w,
                t,
                kind,
                bits as u32,
                (bits >> 32) as u32,
                b.expr.offset,
                b.expr.len,
                choice[0],
                choice[1],
                values,
                slot,
                plain.is_some_and(|n| crate::plain_text_style(p, &n, &b) == Some(true)) as u32,
            ]);
        }
    }
}

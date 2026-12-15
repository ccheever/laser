// Plan tables and replies from the bytecode, theme, style, site and region providers.
use crate::{
    code::{Scan, Value as Literal},
    AdmissionHost, Links, StyleColumn,
};
use exact_core::style_ir::StyleValue;
use exact_plan::{BindingsRow, NodesId, Opcode, Plan, SlotsId, Value};
pub const NONE: u32 = u32::MAX;
pub fn key(b: &BindingsRow) -> u32 {
    ((b.kind as u32) << 16) | u32::from(b.id)
}
pub struct Facts {
    pub d: Vec<u32>,
    pub text: Vec<u8>,
}
fn size(x: usize) -> u32 {
    x.try_into().unwrap()
}

impl Facts {
    pub(super) fn value(
        &mut self,
        p: &Plan,
        v: Option<&Value>,
        b: &BindingsRow,
        styles: Option<&crate::StyleUnit>,
    ) -> u32 {
        let start = size(self.d.len());
        let mut row = [0; 5];
        if let Some(v) = v {
            if let Some(n) = v.as_number() {
                row = [1, n.to_bits() as u32, (n.to_bits() >> 32) as u32, 0, 0];
            } else if let Some(s) = v.as_str() {
                row = [
                    2,
                    size(self.text.len()),
                    size(s.len()),
                    crate::theme::any_token(p, s).is_some() as u32,
                    0,
                ];
                self.text.extend(s.as_bytes());
            } else if let Value::Bool(flag) = v {
                row = [3, *flag as u32, 0, 0, 0];
            }
            if b.kind == exact_plan::BindingKind::Style
                && b.id == crate::vocab::StyleId::Height as u16
            {
                row[4] = match styles.and_then(|s| (s.parse)(p, b, v)) {
                    Some(crate::Declaration::Set(StyleValue::Math(_))) => 1,
                    Some(crate::Declaration::Set(StyleValue::Inset(_))) => 2,
                    Some(crate::Declaration::Set(StyleValue::Length(_))) => 3,
                    _ => 0,
                };
            }
        }
        self.d.extend(row);
        start
    }
    pub fn new<const SELECT: u32>(
        p: &Plan,
        context: Option<(Links, AdmissionHost)>,
        column: Option<StyleColumn>,
        detail: bool,
    ) -> Self {
        let mut d = vec![
            size(p.nodes.len()),
            size(p.bindings.len()),
            size(p.regions.len()),
            size(p.arms.len()),
            size(p.component_uses.len() + p.component_slots.len()),
            0,
            size(p.component_defs.len()),
            crate::theme::any_token(p, "100%").is_some() as u32,
            crate::theme::any_token(p, "0%").is_some() as u32,
            (column == Some(StyleColumn::Terminal)) as u32,
            column
                .and_then(crate::vocab::list_row_inset)
                .map_or(NONE, f32::to_bits),
            SELECT,
            0,
            crate::IMAGE_NODES as u32,
            0,
            0,
            0,
            0,
        ];
        if let Some((l, h)) = context {
            d[12] = l.property_mask;
            d[14] = l.regions.and_then(|r| r.kept).is_some() as u32;
            d[15] = crate::theme::contextual(l) as u32;
            d[16] = (h == AdmissionHost::AppKit) as u32;
            d[17] = h.uikit_viewport(l.style_column) as u32;
        }
        let mut arms = vec![None; p.bindings.len()];
        let mut events = vec![];
        for (i, n) in p.nodes.iter().enumerate() {
            for j in n.bindings.iter() {
                arms[j.0 as usize] = n.arm;
            }
            d.extend([
                u32::from(n.node_type),
                n.parent.map_or(NONE, |x| x.0),
                n.arm.map_or(NONE, |x| x.0),
                exact_core_regions::template::layout_parent(p, &n).map_or(NONE, |x| x.0),
                crate::sites::enclosing(p, NodesId(size(i))).map_or(NONE, |x| x.0),
                n.bindings.start,
                n.bindings.len,
                size(events.len()),
                n.handlers.len,
                crate::sites::button(p, &n) as u32,
            ]);
            events.extend(n.handlers.iter().map(|h| p.handler(h).event as u32));
        }
        let bindings = d.len();
        d.resize(bindings + 12 * p.bindings.len(), 0);
        for r in p.regions.iter() {
            d.extend([
                r.parent.map_or(NONE, |x| x.0),
                r.arm.map_or(NONE, |x| x.0),
                r.kind as u32,
                r.arms.start,
                r.arms.len,
            ]);
        }
        for x in p.component_uses.iter() {
            d.extend([x.parent.map_or(NONE, |x| x.0), x.arm.map_or(NONE, |x| x.0)]);
        }
        for x in p.component_slots.iter() {
            d.extend([x.parent.map_or(NONE, |x| x.0), x.arm.map_or(NONE, |x| x.0)]);
        }
        for (caller, fill) in exact_core_regions::template::component_fills(p) {
            d[5] += 1;
            d.extend([caller.arm.map_or(NONE, |x| x.0), caller.def.0, fill.0]);
        }
        let start = size(d.len());
        for i in 0..p.nodes.len() {
            d[18 + i * 10 + 7] += start;
        }
        d.extend(events);
        let mut f = Self { d, text: vec![] };
        let styles = context.and_then(|(l, _)| l.styles);
        for (i, b) in p.bindings.iter().enumerate() {
            let code = p.code(b.expr);
            let literal = crate::literal_value(p, &b);
            let v = f.value(p, literal.as_ref(), &b, styles);
            let mut row = [
                key(&b),
                b.written as u32,
                v,
                0,
                NONE,
                0,
                NONE,
                NONE,
                NONE,
                v,
                0,
                0,
            ];
            if let Some(id) = crate::direct(code, Opcode::LoadDerive) {
                row[7] = Opcode::LoadDerive as u32;
                if let Some(r) = p.derives.get(id as usize) {
                    row[8] = (r.unsettled as u32) << 16 | p.type_(r.ty).kind as u32;
                    let lit = Scan::default()
                        .literal(p.code(r.body))
                        .ok()
                        .map(|l| match l {
                            Literal::Number(n) => Value::Number(n),
                            Literal::Str(s) => Value::str(p.str(s)),
                            Literal::Bool(x) => Value::Bool(x),
                        });
                    row[9] = f.value(p, lit.as_ref(), &b, None);
                }
            }
            for op in [Opcode::Str, Opcode::LoadSlot] {
                if crate::direct(code, op).is_some() {
                    row[7] = op as u32;
                }
            }
            if detail && literal.is_none() && b.kind == exact_plan::BindingKind::Style {
                for (j, minimum) in [(3, false), (5, true)] {
                    row[j] = size(f.d.len());
                    if crate::code::binding_values::<0>(p, &b, minimum, false, |v| {
                        f.value(p, Some(&v), &b, styles);
                        Some(())
                    })
                    .is_some()
                    {
                        row[j + 1] = (size(f.d.len()) - row[j]) / 5;
                    }
                }
                row[10] = size(f.d.len());
                Scan::default().walk(code, |ins| {
                    let mut flags = 0;
                    let components = SELECT & crate::COMPONENTS != 0;
                    match ins.op {
                        Opcode::LoadBound | Opcode::LoadItem | Opcode::LoadIndex => {
                            flags = if components {
                                crate::display_scope::guard_payload::<true>(
                                    p,
                                    None,
                                    arms[i],
                                    ins.operand as usize,
                                    ins.op,
                                )
                            } else {
                                crate::display_scope::guard_payload::<false>(
                                    p,
                                    None,
                                    arms[i],
                                    ins.operand as usize,
                                    ins.op,
                                )
                            } as u32;
                        }
                        Opcode::LoadSlot => {
                            let slot = SlotsId(ins.operand as u32);
                            let r = p.slot(slot);
                            let scope = r.owner.map(|o| {
                                if components {
                                    crate::grid_guard_in_scope::<true>(p, arms[i], o)
                                } else {
                                    crate::grid_guard_in_scope::<false>(p, arms[i], o)
                                }
                            });
                            flags = r.late as u32
                                | ((p.route_hold_slot() == Some(slot)) as u32) << 1
                                | (crate::code::external_slot(p, slot) as u32) << 2
                                | (scope.is_some() as u32) << 3
                                | (scope.unwrap_or(false) as u32) << 4;
                        }
                        _ => {}
                    }
                    f.d.extend([ins.op as u32, flags]);
                    row[11] += 1;
                });
            }
            f.d[bindings + i * 12..bindings + i * 12 + 12].copy_from_slice(&row);
        }
        f
    }
}

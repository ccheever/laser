use exact_core_regions::template::component_scopes;
use exact_plan::{ArmsId, Code, Opcode};

fn arm_id(a: Option<ArmsId>) -> u32 {
    a.map_or(u32::MAX, |id| id.0)
}

impl Query {
    pub fn frames(p: &Plan, components: bool, with_calls: bool) -> Self {
        let mut q = Self::from(vec![
            components as u32,
            size(p.component_defs.len()),
            size(p.arms.len()),
            0,
            0,
            0,
            0,
            0,
        ]);
        for (i, arm) in p.arms.iter().enumerate() {
            let row = p.region(arm.region);
            q.a.extend([
                arm_id(row.arm),
                row.kind as u32,
                row.arms.start,
                p.is_component_region(arm.region) as u32,
                p.component_defs.iter().any(|d| d.arm.0 == size(i)) as u32,
            ]);
        }
        if with_calls {
            for (caller, scope) in p.component_uses.iter().zip(component_scopes(p)) {
                q.a.extend([
                    p.component_def(caller.def).arm.0,
                    scope.captured as u32,
                    arm_id(scope.slot_arm),
                    arm_id(caller.arm),
                ]);
                q.a[3] += 1;
            }
        }
        q
    }

    pub fn expression(&mut self, p: &Plan, expr: Code) -> u32 {
        let bytes = p.code(expr);
        let at = self.a.len();
        self.a
            .extend([crate::code::valid_guard_flow(bytes) as u32, 0]);
        crate::code::Scan::default().walk(bytes, |s| {
            let arg = match s.op {
                Opcode::Jump | Opcode::JumpIfFalse | Opcode::JumpIfNone
                    if s.operand == bytes.len() as u64 =>
                {
                    u32::MAX
                }
                _ => s.operand as u32,
            };
            self.a.extend([s.op as u32, arg]);
            self.a[at + 1] += 1;
        });
        size(at)
    }

    pub fn inputs(p: &Plan, order: &[usize], components: bool) -> Self {
        let mut q = Self::frames(p, components, components);
        let mut code = vec![];
        q.a[4] = size(p.derives.len());
        q.a[5] = size(p.slots.len());
        for (i, d) in p.derives.iter().enumerate() {
            q.a.extend([
                arm_id(d.owner),
                d.unsettled as u32,
                p.component_prop(size(i)).is_some() as u32,
                0,
            ]);
            code.push((q.a.len() - 1, d.body));
        }
        for s in p.slots.iter() {
            q.a.extend([arm_id(s.owner), s.late as u32, 0, 0]);
            code.push((q.a.len() - 1, s.init));
        }
        for caller in p.component_uses.iter() {
            let def = p.component_def(caller.def);
            for (prop, arg) in def.props.iter().zip(caller.args.iter()) {
                q.a.extend([prop.0, arm_id(caller.arm), 0, 0]);
                code.push((q.a.len() - 2, p.arg(arg).expr));
                q.a[6] += 1;
            }
        }
        q.a[7] = size(order.len());
        q.a.extend(order.iter().copied().map(size));
        for (i, expr) in code {
            q.a[i] = q.expression(p, expr);
        }
        q
    }

    pub fn guard(&mut self, id: Option<ArmsId>, target: u32, op: u32) {
        self.a.extend([arm_id(id), target, op]);
    }
}

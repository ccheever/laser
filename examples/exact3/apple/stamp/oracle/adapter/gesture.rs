use exact_core_plan::presentation;
use exact_plan::{BindingsRow, Plan};

pub fn needs_gesture_bridge(plan: &Plan) -> bool {
    let (nodes, events, bindings) = crate::wire::gesture(plan);
    crate::ast::ast_bridge(&nodes, &events, &bindings).unwrap()
}

pub fn presentation_style(plan: &Plan, b: &BindingsRow, gesture: bool) -> bool {
    match crate::ast::ast_presentation(b.id.into(), gesture).unwrap() {
        0 => false,
        1 => presentation::planar_rotation(plan, b).is_some(),
        2 => presentation::carries(plan, b),
        _ => unreachable!(),
    }
}

pub fn has_gesture(plan: &Plan, node: &exact_plan::NodesRow) -> bool {
    use exact_plan::{bytecode::instructions, Opcode as Op, Stdlib, StrId, TypesId};
    node.bindings.iter().any(|id| {
        let b = plan.binding(id);
        let mut code = vec![];
        let mut text = vec![];
        for op in instructions(plan.code(b.expr)) {
            let Ok(op) = op else {
                code.extend([0, 255, 0, 0]);
                break;
            };
            let Ok(pc) = u32::try_from(op.pc) else {
                return false;
            };
            let Ok(mut arg) = u32::try_from(op.args[0]) else {
                return false;
            };
            let mut aux = 0;
            match op.op {
                Op::Str => {
                    let v = plan.str(StrId(arg));
                    let Some(end) = text.len().checked_add(v.len()) else {
                        return false;
                    };
                    let Ok(start) = u32::try_from(text.len()) else {
                        return false;
                    };
                    let Ok(stop) = u32::try_from(end) else {
                        return false;
                    };
                    arg = start;
                    text.extend_from_slice(v.as_bytes());
                    aux = stop;
                }
                Op::Record => {
                    let Ok(n) = u32::try_from(plan.type_(TypesId(arg)).fields.len) else {
                        return false;
                    };
                    aux = n;
                }
                Op::Call => {
                    aux = u8::try_from(arg)
                        .ok()
                        .and_then(Stdlib::from_wire)
                        .and_then(|f| u32::try_from(f.arity()).ok())
                        .unwrap_or(u32::MAX);
                }
                _ => (),
            }
            if code.len() > u32::MAX as usize - 4 {
                return false;
            }
            code.extend([pc, op.op as u32, arg, aux]);
        }
        crate::ast::ast_dataset(
            b.kind as u32,
            b.id.into(),
            &code,
            &text,
            &mut vec![0; code.len() / 4],
        )
        .unwrap()
    })
}

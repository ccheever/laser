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
            let mut arg = op.args[0] as u32;
            let mut aux = 0;
            match op.op {
                Op::Str => {
                    let v = plan.str(StrId(arg));
                    arg = text.len() as u32;
                    text.extend_from_slice(v.as_bytes());
                    aux = text.len() as u32;
                }
                Op::Record => aux = plan.type_(TypesId(arg)).fields.len as u32,
                Op::Call => {
                    aux = Stdlib::from_wire(arg as u8).map_or(u32::MAX, |f| f.arity() as u32)
                }
                _ => (),
            }
            code.extend([op.pc as u32, op.op as u32, arg, aux]);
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

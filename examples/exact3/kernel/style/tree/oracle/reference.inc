use exact_kernel_style::{
    style_tree::{StyleOp, StyleTree},
    *,
};
fn operation(tag: u32, id: u32, kind: u32, kids: &[u32]) -> StyleOp {
    match tag {
        0 => StyleOp::CreateView {
            id,
            node_type: NodeType::from_wire(kind as u8).unwrap(),
        },
        1 => StyleOp::SetProp {
            id,
            prop: PropId::TestId,
            value: "node".into(),
        },
        2 => StyleOp::SetStyle {
            id,
            patch: Box::new(StyleProps::default()),
        },
        3 => StyleOp::SetChildren {
            id,
            children: kids.to_vec(),
        },
        4 => StyleOp::AttachRoot { id },
        _ => unreachable!(),
    }
}
fn next(state: &mut u64) -> u32 {
    *state ^= *state >> 12;
    *state ^= *state << 25;
    *state ^= *state >> 27;
    (state.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 32) as u32
}

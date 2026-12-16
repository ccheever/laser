use exact_kernel_style::style_tree::StyleOp as Op;

pub fn pack(ops: &[Op]) -> Vec<u8> {
    let mut b = vec![u32::try_from(ops.len()).unwrap()];
    let mut kids = Vec::new();
    for (i, op) in ops.iter().enumerate() {
        let i = i as u32;
        b.extend(match op {
            Op::CreateView { id, node_type } => [0, *id, *node_type as u32, 0, 0, 0, 0, 0],
            Op::SetProp { id, prop, .. } => [1, *id, 0, *prop as u32, i, 0, 0, 0],
            Op::SetStyle { id, .. } => [2, *id, 0, 0, 0, i, 0, 0],
            Op::SetChildren { id, children } => {
                let at = u32::try_from(kids.len()).unwrap();
                kids.extend_from_slice(children);
                [
                    3,
                    *id,
                    0,
                    0,
                    0,
                    0,
                    at,
                    u32::try_from(children.len()).unwrap(),
                ]
            }
            Op::AttachRoot { id } => [4, *id, 0, 0, 0, 0, 0, 0],
        });
    }
    b.into_iter()
        .chain(kids)
        .flat_map(u32::to_le_bytes)
        .collect()
}

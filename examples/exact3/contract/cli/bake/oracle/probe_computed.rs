// Compare against the actual StyleTree on separate inherited slots.
// Plain views have no platform or bare text starts.
fn computed_case(bits: u32, seed: u32) {
    use exact_kernel_style::{Direction, NodeType, StyleProps, StyleId, style_tree::{StyleOp, StyleTree}};
    let mut tree = StyleTree::new();
    let mut doc = StyleProps::default();
    doc.font_size = if bits & 64 == 0 { 16. } else { 23. };
    if doc.font_size != 16. { doc.mask.set(StyleId::FontSize); }
    tree.set_root_font_size(doc.font_size).unwrap();
    let mut ops = Vec::new();
    for id in 1..=3 {
        ops.push(StyleOp::CreateView { id, node_type: NodeType::View });
        let mut style = StyleProps::default();
        let mask = bits >> (2 * (id - 1));
        if mask & 1 != 0 {
            style.mask.set(StyleId::Direction);
            style.direction = if seed & (1 << id) == 0 { Direction::Ltr } else { Direction::Rtl };
        }
        if mask & 2 != 0 {
            style.mask.set(StyleId::FontSize);
            style.font_size = (seed.rotate_left(5*id) % 512) as f32 * 0.125;
        }
        ops.push(StyleOp::SetStyle { id, patch: Box::new(style) });
        if id > 1 { ops.push(StyleOp::SetChildren { id: id-1, children: vec![id] }); }
    }
    ops.push(StyleOp::AttachRoot { id: 1 });
    tree.apply(&ops).unwrap();
    let node = tree.node(3).unwrap();
    let dir = node.computed_row(StyleId::Direction, |r| r.direction);
    let em = node.computed_row(StyleId::FontSize, |r| r.font_size);
    let mut input = computed_loan::doc(&doc);
    for id in (1..=3).rev() {
        computed_loan::append(&mut input, tree.node(id).unwrap(), [None;2], None);
    }
    let result: Vec<_> = [u32::from(matches!(dir, Direction::Rtl)), em.to_bits()]
        .into_iter().flat_map(u32::to_le_bytes).collect();
    vector("computed", &input, &result);
}

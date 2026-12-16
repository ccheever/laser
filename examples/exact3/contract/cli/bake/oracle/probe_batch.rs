pub fn batch_case(x: u32, y: u32, case: u32) {
    use exact_kernel_style::{NodeType, PropId, PropValue, StyleProps, style_tree::StyleOp as Op};
    let other = if x == y { !x } else { y };
    let mut ops = vec![Op::CreateView {
        id: x,
        node_type: NodeType::View,
    }];
    match case {
        0 => ops.clear(),
        1 => ops.push(Op::AttachRoot { id: other }),
        2 => ops.push(Op::SetChildren {
            id: other,
            children: vec![x],
        }),
        _ => {
            ops.push(Op::CreateView {
                id: other,
                node_type: NodeType::Text,
            });
            ops.push(Op::SetProp {
                id: other,
                prop: PropId::Text,
                value: PropValue::Str("text".into()),
            });
            ops.push(Op::SetStyle {
                id: x,
                patch: Box::new(StyleProps::default()),
            });
            ops.push(Op::SetChildren {
                id: x,
                children: vec![other],
            });
            ops.push(Op::AttachRoot { id: x });
            ops.push(Op::AttachRoot { id: x });
            if case == 4 {
                ops.push(Op::AttachRoot { id: other });
            }
        }
    }
    let mut batch = crate::batch_loan::Batch::default();
    for op in &ops {
        batch.push(op.clone());
    }
    let input = batch.finish();
    let mut tree = StyleTree::new();
    let answer = match tree.apply(&ops) {
        Err(msg) => [1u32.to_le_bytes().as_slice(), msg.as_bytes()].concat(),
        Ok(()) => {
            let roots = tree.roots();
            let mut rows = vec![0, roots.len() as u32];
            rows.extend(roots);
            let views: Vec<_> = ops
                .iter()
                .filter_map(|op| match op {
                    Op::CreateView { id, .. } => tree.node(*id),
                    _ => None,
                })
                .collect();
            rows.push(views.len() as u32);
            for v in views {
                let children = v.children();
                rows.extend([v.id, v.node_type as u32, children.len() as u32]);
                rows.extend(children);
            }
            let mut handle = 0;
            for op in &ops {
                if let Op::SetProp { id, .. } | Op::SetStyle { id, .. } = op {
                    rows.extend([handle, tree.node(*id).unwrap().id]);
                    handle += 1;
                }
            }
            seam_bytes(rows)
        }
    };
    crate::vector("batch", &input, &answer);
}

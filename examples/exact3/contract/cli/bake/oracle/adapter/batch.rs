// Reconstruct the public typed interface for the Rust layout consumers.
// Nodes, links, ordered roots and payload destinations come from K.
fn materialize(
    builder: &mut tree::TreeBuilder<'_>,
) -> Result<Vec<exact_kernel_style::style_tree::StyleOp>, String> {
    use crate::batch_loan::Payload;
    use exact_kernel_style::{NodeType, style_tree::StyleOp as Op};
    let loan = builder.ops.finish();
    let out = invoke(cli_k::cli_bake_batch, &loan, loan.len() + 64);
    if word(&out, 0) != 0 {
        return Err(String::from_utf8(out[4..].to_vec()).unwrap());
    }
    let mut data = out[4..].chunks_exact(4).map(|p| word(p, 0));
    let nr = data.next().unwrap();
    let roots: Vec<_> = data.by_ref().take(nr as usize).collect();
    let mut typed = Vec::new();
    let mut links = Vec::new();
    for _ in 0..data.next().unwrap() {
        let id = data.next().unwrap();
        let node_type = NodeType::from_wire(data.next().unwrap() as u8).unwrap();
        typed.push(Op::CreateView { id, node_type });
        let nc = data.next().unwrap();
        if nc != 0 {
            let children = data.by_ref().take(nc as usize).collect();
            links.push(Op::SetChildren { id, children });
        }
    }
    while let Some(i) = data.next() {
        let id = data.next().unwrap();
        let payload = builder.ops.payloads[i as usize].take().unwrap();
        typed.push(match payload {
            Payload::Property(prop, value) => Op::SetProp { id, prop, value },
            Payload::Patch(patch) => Op::SetStyle { id, patch },
        })
    }
    typed.extend(links);
    for id in roots {
        builder.projection.edit(2, id, &[]);
        typed.push(Op::AttachRoot { id });
    }
    Ok(typed)
}

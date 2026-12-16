        let mut counts=[0;3];
        while let Some(id)=stack.pop() {
            let Some(node)=tree.node(id) else { continue };
            let step=cli_k::cli_snapshot_inline(node.node_type as u32, node.style.display==Display::None,
                node.props.str(PropId::Type).unwrap_or("").as_bytes(),
                node.props.str(PropId::SemanticTag).unwrap_or("").as_bytes(),&mut counts).unwrap();
            match step {
                0=>(),
                1=>stack.extend(node.children()),
                _=>unreachable!("invalid preview counters"),
            }
        }
        let [text,images,other]=counts;
        if !cli_k::cli_snapshot_inline_accept(&counts).unwrap() {

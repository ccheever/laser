fn choices(node: &Node, target: usize) -> Vec<[u32; 3]> {
    let children: Vec<u32> = node
        .children
        .iter()
        .flat_map(|c| {
            [
                u32::try_from(c.reduction_id).unwrap(),
                c.children.len().try_into().unwrap(),
            ]
        })
        .collect();
    let simpler: Vec<u32> = node
        .properties
        .iter()
        .map(crate::lc_ledger::simpler)
        .collect();
    let mut buf = vec![
        0;
        crate::lc_ledger::capacity(
            12,
            3,
            children
                .len()
                .saturating_add(simpler.len())
                .saturating_add(node.text.len())
        )
    ];
    loop {
        let n = crate::lc::lc_reduce_edits(
            &children,
            &simpler,
            target.try_into().unwrap(),
            node.text.as_bytes(),
            &mut buf,
        )
        .unwrap();
        if n == -1 {
            buf.resize(crate::lc_ledger::grow(buf.len()), 0);
            continue;
        }
        return buf[..usize::try_from(n).unwrap()]
            .chunks_exact(3)
            .map(|s| s.try_into().unwrap())
            .collect();
    }
}

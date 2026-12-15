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
        .map(|p| p.simpler().len().try_into().unwrap())
        .collect();
    let mut buf = vec![0; 3 * (4 + children.len() + simpler.len() + node.text.len())];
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
            buf.resize(buf.len() * 2, 0);
            continue;
        }
        return buf[..usize::try_from(n).unwrap()]
            .chunks_exact(3)
            .map(|s| s.try_into().unwrap())
            .collect();
    }
}
fn apply(node: &mut Node, [op, i, j]: [u32; 3]) {
    let i = i as usize;
    match op {
        0 => node.children.clear(),
        1 => {
            node.children.remove(i);
        }
        2 => {
            let child = node.children.remove(i);
            node.children.splice(i..i, child.children);
        }
        3 => node.properties.clear(),
        4 => {
            node.properties.remove(i);
        }
        5 => node.properties[i] = node.properties[i].simpler()[j as usize].clone(),
        6 => node.text.clear(),
        7 => {
            node.text.remove(i);
        }
        8 => node.text = "X".into(),
        _ => unreachable!(),
    }
}

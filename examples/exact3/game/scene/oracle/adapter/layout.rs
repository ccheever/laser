use crate::laser_lane as k;

fn layout(part: &Part) -> Result<(Vec<k::GsRowPlan>, Vec<k::GsHolePath>), Fragment> {
    let nodes: Vec<_> = part.nodes.iter().map(|v| k::GsNode {
        parent: v.parent, first: v.first, count: v.count.into(),
    }).collect();
    let paths: Vec<_> = part.paths.iter().map(|p| p.node).collect();
    let mut tags = Vec::new();
    let mut holes: Vec<_> = part.holes.iter().map(|h| {
        let start = u32::try_from(tags.len()).expect("path pool offset");
        tags.extend_from_slice(&h.path);
        k::GsHolePath { row: h.row, start, size: u32::try_from(h.path.len()).unwrap(), ordinal: 0 }
    }).collect();
    let mut rows = vec![k::GsRowPlan::default(); part.rows.len()];
    match k::gs_layout(&nodes, &paths, part.prefab, &tags, &mut holes, &mut rows).unwrap() {
        0 => Ok((rows, holes)),
        1 => Err(no::malformed("nodes in creation order, with their rows in order")),
        2 => Err(no::malformed("every row a node's, key paths by node")),
        3 => Err(no::malformed("a prefab of one root at node zero, unkeyed")),
        _ => unreachable!("all path extents were constructed from the same pool"),
    }
}

fn origin_key(id: exact_core::SlotId) -> u64 {
    (u64::from(id.generation) << 32) | u64::from(id.slot)
}

impl<const DATA: bool, const EDITS: bool, const ROUTES: bool, const SELECT: u32>
    CoreEngine<DATA, EDITS, ROUTES, SELECT>
where
    Self: DataPath,
{
    fn origin_nodes(&self, images: bool) -> Vec<u32> {
        let Some(s) = self.session.as_ref() else {
            return Vec::new();
        };
        let reader = s.reader();
        let roots: Vec<_> = self
            .view
            .sites
            .roots
            .iter()
            .copied()
            .map(origin_key)
            .collect();
        let mut edges = Vec::new();
        let rows: Vec<_> = (0..reader.len())
            .map(|i| {
                let id = reader.node_at(i).unwrap().id;
                let order = reader.child_order(id);
                let first = edges.len() as u32;
                edges.extend(
                    (0..order.len())
                        .filter_map(|j| order.get(j))
                        .map(origin_key),
                );
                let kind = self
                    .view
                    .sites
                    .site(s.core(), id)
                    .map(|p| p.1.declaration)
                    .filter(|&d| d != exact_core_plan::lists::VIEW)
                    .map(|d| self.plan.node(exact_plan::NodesId(d)).node_type);
                k::CeOriginMount {
                    key: origin_key(id),
                    first,
                    count: edges.len() as u32 - first,
                    kind: kind.map_or(u32::MAX, u32::from),
                    number: reader.number(id).unwrap(),
                }
            })
            .collect();
        let mut result = vec![0; rows.len()];
        loop {
            let count = k::ce_origin_preorder(&rows, &roots, &edges, images, &mut result).unwrap();
            match count >> 32 {
                0 => {
                    result.truncate(count as usize);
                    return result;
                }
                1 if result.len() < u32::MAX as usize => {
                    let next = result.len().saturating_mul(2).clamp(1, u32::MAX as usize);
                    result.resize(next, 0);
                }
                2 => panic!("malformed mounted reader"),
                _ => panic!("mounted reader exceeds ABI capacity"),
            }
        }
    }
}

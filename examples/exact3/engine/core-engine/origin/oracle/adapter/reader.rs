fn origin_key(id: exact_core::SlotId) -> u64 {
    (u64::from(id.generation) << 32) | u64::from(id.slot)
}

impl<const DATA: bool, const EDITS: bool, const ROUTES: bool, const SELECT: u32>
    CoreEngine<DATA, EDITS, ROUTES, SELECT>
where
    Self: DataPath,
{
    fn origin_shell(&self) -> k::CeEngine {
        k::CeEngine {
            session_id: self.view.scene.session(),
            session: self.session.is_some() as u32,
            plan: 1,
            ..Default::default()
        }
    }

    fn origin_nodes(&self, select: fn(bool, u32) -> Result<bool, k::LaserError>) -> Vec<u32> {
        let Some(s) = self.session.as_ref() else {
            return Vec::new();
        };
        let reader = s.reader();
        let mut result = Vec::new();
        let mut children: Vec<_> = self
            .view
            .sites
            .roots
            .iter()
            .copied()
            .map(origin_key)
            .collect();
        let mut stack = Vec::new();
        let mut top = 0u32;
        loop {
            stack.resize(top as usize + children.len(), 0);
            let size = k::ce_origin_children(&children, top, &mut stack).unwrap();
            if size == 0 {
                break;
            }
            top = u32::try_from(size).unwrap() - 1;
            let key = stack[top as usize];
            let slot = exact_core::SlotId {
                slot: key as u32,
                generation: (key >> 32) as u32,
            };
            let decl = self
                .view
                .sites
                .site(s.core(), slot)
                .map(|p| p.1.declaration)
                .filter(|d| *d != exact_core_plan::lists::VIEW);
            let kind = decl.map(|d| self.plan.node(exact_plan::NodesId(d)).node_type);
            if select(decl.is_some(), kind.unwrap_or_default().into()).unwrap() {
                if let Some(n) = reader.number(slot) {
                    result.push(n);
                }
            }
            let order = reader.child_order(slot);
            children.clear();
            children.extend(
                (0..order.len())
                    .filter_map(|i| order.get(i))
                    .map(origin_key),
            );
        }
        result
    }
}

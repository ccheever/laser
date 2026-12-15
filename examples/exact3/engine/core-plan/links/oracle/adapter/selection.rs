impl crate::Links {
    pub(super) fn selects_list_shape<const SELECT: u32>(self, p: &Plan) -> bool {
        // Loan short blocks without a heap allocation.
        let mut nodes = p.nodes.iter();
        let mut types = [0; 64];
        loop {
            let mut n = 0;
            for node in nodes.by_ref().take(types.len()) {
                types[n] = node.node_type;
                n += 1;
            }
            if k::cp_links_selects_list(SELECT, self.property_mask, &types[..n]).unwrap() {
                return true;
            }
            if n < types.len() {
                return false;
            }
        }
    }
    pub(super) fn selected_regions<const SELECT: u32>(
        self,
        p: &Plan,
    ) -> Option<crate::RegionLinks> {
        let lists = self.regions.is_some() && self.selects_list_shape::<SELECT>(p);
        let cmd =
            k::cp_links_selected_regions(self.regions.is_some(), SELECT, self.property_mask, lists)
                .unwrap();
        let mut region = self.regions?;
        match cmd {
            0 => {}
            1 => region.shape = check::<false, SELECT>,
            2 => region.shape = check::<true, SELECT>,
            _ => unreachable!(),
        }
        Some(region)
    }
}

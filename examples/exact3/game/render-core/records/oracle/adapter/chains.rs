#[derive(Default)]
struct EntityIndex {
    heads: Vec<u32>,
    links: Vec<k::RcEntityLink>,
}

impl EntityIndex {
    fn link(&mut self, entity: u32, generation: u32, part: u32, index: u32) {
        let heads = self.heads.len().max(entity as usize + 1);
        let links = self.links.len().max(index as usize + 1);
        self.heads.resize(heads, NONE);
        self.links.resize_with(links, Default::default);
        assert!(k::rc_store_link(
            &mut self.heads,
            &mut self.links,
            entity,
            generation,
            part,
            index,
        )
        .unwrap());
    }
}

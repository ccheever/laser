impl Tree {
    pub(crate) fn geometry_leaves(&self, bound:Aabb, hit:impl FnMut(u32)) {
        let mut ids=vec![0;self.state.nodes as usize];
        let walk=kt::p3_geo_leaves(&self.loan(),&self.words,&bounds_in(bound),&mut ids).unwrap();
        assert_eq!(walk.at,u32::MAX);
        assert_ne!(walk.count,u32::MAX);
        ids[..walk.count as usize].iter().copied().for_each(hit);
        self.visits.set(self.visits.get()+walk.visits);
    }
}

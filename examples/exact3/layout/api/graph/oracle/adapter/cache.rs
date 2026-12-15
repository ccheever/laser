pub struct NodeCache {
    pub(crate) observed: Option<Box<crate::incremental::ObservedNode>>,
    arena: FragmentArena,
    node: NodeKey,
    data: Option<Box<[u64; 132]>>,
}
impl NodeCache {
    pub fn new(arena: &FragmentArena, node: NodeKey) -> Self {
        Self {
            observed: None,
            arena: arena.clone(),
            node,
            data: None,
        }
    }
    fn observe(&self, node: NodeKey, op: u32) -> bool {
        k::la_graph_observed(key(self.node), key(node), self.observed.is_some(), op).unwrap()
    }
    fn update(&mut self, src: &[u64]) {
        let mut s = self.arena.store.borrow_mut();
        let g = &mut s.graph;
        if src[0] == 7 || src[0] == 8 {
            assert!(
                k::la_graph_live(&g.slots, src[6].try_into().unwrap()).unwrap(),
                "unknown fragment"
            );
        }
        g.reserve(12);
        let data = self.data.get_or_insert_with(|| {
            let mut words = Box::new([0; 132]);
            assert!(k::la_graph_new_cache(&mut *words, key(self.node)).unwrap());
            words
        });
        let accepted = k::la_graph_cache(
            &mut g.slots,
            &g.rows,
            &mut g.fifo,
            data.as_mut(),
            src,
            &mut [0; 2],
        )
        .unwrap();
        if !accepted && (src[0] == 7 || src[0] == 8) {
            // Recover the diagnostic payload only after K has refused.
            let row = g.copy(FragmentId(src[6].try_into().unwrap()));
            let actual = NodeKey {
                index: row[0] as u32,
                generation: (row[0] >> 32) as u32,
            };
            assert_eq!(actual, self.node);
            if src[0] == 8 {
                assert_eq!(
                    (SpaceId(row[1] as u32), Epoch(row[2])),
                    (SpaceId(src[3] as u32), Epoch(src[4]))
                );
            }
        }
        assert!(accepted);
    }
    fn read(&self, src: &[u64]) -> Option<[u64; 2]> {
        let mut dst = [0; 2];
        let data = self.data.as_deref().unwrap_or(&[0; 132]);
        k::la_graph_cache_read(data, src, &mut dst)
            .unwrap()
            .then_some(dst)
    }
    pub(crate) fn evict_older_epochs(&mut self, epoch: Epoch) {
        self.update(&[4, epoch.0]);
    }
    pub fn store(&mut self, solver: crate::Solver, kind: CacheKind, id: FragmentId) {
        self.update(&[
            7,
            solver as u64,
            kind as u64,
            0,
            0,
            key(self.node),
            id.0 as u64,
        ]);
    }
    pub(crate) fn store_finished(
        &mut self,
        solver: crate::Solver,
        kind: CacheKind,
        id: FragmentId,
        space: SpaceId,
        epoch: Epoch,
        evict_older: bool,
    ) -> (HeightProof, Option<EstimateRevision>) {
        let edges = self.arena.space(space);
        self.update(&[
            8,
            solver as u64,
            kind as u64,
            space.0 as u64,
            epoch.0,
            key(self.node),
            id.0 as u64,
            evict_older as u64,
            opt(edges.exclusions.map(|e| e.0)),
            opt(edges.incoming_break.map(|t| t.0)),
        ]);
        self.arena.store.borrow_mut().spaces.release_edges(space);
        self.arena.with(id, |f| (f.proof, f.provisional))
    }
    pub(crate) fn held(&self) -> impl Iterator<Item = FragmentId> + '_ {
        (0..8).filter_map(|i| self.read(&[5, i]).map(|d| FragmentId(d[0] as u32)))
    }
    pub fn lookup(
        &self,
        solver: crate::Solver,
        kind: CacheKind,
        key: Key,
    ) -> Option<(FragmentId, HeightProof)> {
        self.read(&[6, solver as u64, kind as u64, key.0.0 as u64, key.1.0])
            .map(|d| (FragmentId(d[0] as u32), proof(d[1])))
    }
    pub fn store_intrinsic(
        &mut self,
        solver: crate::Solver,
        key: IntrinsicInput,
        sizes: MinMaxSizes,
    ) {
        let mut args = [0; 10];
        args[0] = 1;
        args[1] = solver as u64;
        args[2..9].copy_from_slice(&intrinsic_words(key));
        args[9] = xy(sizes.min_content, sizes.max_content);
        self.update(&args);
    }
    pub fn intrinsic(&self, solver: crate::Solver, key: IntrinsicInput) -> Option<MinMaxSizes> {
        let mut args = [0; 9];
        args[0] = 2;
        args[1] = solver as u64;
        args[2..].copy_from_slice(&intrinsic_words(key));
        self.read(&args).map(|d| MinMaxSizes {
            min_content: U::from_raw(hi(d[0])),
            max_content: U::from_raw(lo(d[0])),
        })
    }
}
impl Drop for NodeCache {
    fn drop(&mut self) {
        if let Some(obs) = &mut self.observed {
            obs.release_all(&self.arena);
        }
        if self.data.is_some() {
            self.update(&[3, 0]);
        }
    }
}

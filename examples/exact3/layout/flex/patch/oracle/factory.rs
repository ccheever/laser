// Construct the same private scratch a cold job supplies, without
// changing any solver or visibility in the pinned sources.
impl ColdContext<'_> {
    pub fn fx_patch(
        arena: &FragmentArena,
        parent: NodeKey,
        serial: u64,
        entries: &[(NodeKey, Solver, FragmentId)],
        f: impl FnOnce(&mut ColdContext<'_>),
        record: bool,
    ) {
        let mut leaves = Pages::default();
        let mut marks = NodeMarks::default();
        let mut pool = Default::default();
        let mut builtin = [0; 3];
        let registry = SolverRegistry::new(|_, _| Err(LayoutRefusal::UnlinkedSolver("block")));
        let mut obs = ColdObsSink::default();
        let mut caches = Pages::default();
        let mut obs_node = crate::incremental::ObservedNode::default();
        obs_node.run_serial = serial;
        caches.cache_for(arena, parent).observed = Some(Box::new(obs_node));
        for &(node, solver, id) in entries {
            caches
                .cache_for(arena, node)
                .store(solver, CacheKind::Layout, id);
        }
        let mut cold = ColdContext::new(
            &mut leaves,
            None,
            &mut marks,
            &mut pool,
            &mut builtin,
            &registry,
            Some(&caches),
            None,
            false,
            None,
            record.then_some(&mut obs),
        );
        f(&mut cold);
    }
}

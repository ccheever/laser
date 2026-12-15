// Construct an API observation for an unchanged row in a saved run.
// Cache teardown releases the retained fragment.
pub fn fx_with_prior(
    arena: &crate::FragmentArena,
    node: crate::NodeKey,
    prior: &[(crate::NodeKey, crate::FragmentId)],
    run: impl FnOnce(ChildAnswers<'_>),
) {
    let mut caches = crate::pages::Pages::<crate::NodeCache>::default();
    for &(key, id) in prior {
        let mut record = crate::incremental::ObservedNode::default();
        record.parent = Some(node);
        record.parent_run = 9;
        arena.retain(id);
        record.accepted = Some(id);
        caches.cache_for(arena, key).observed = Some(alloc::boxed::Box::new(record));
    }
    run(ChildAnswers {
        serial: 9,
        caches: &caches,
    });
}

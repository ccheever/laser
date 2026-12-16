
// An invalid same-parent move overflows while computing a dirty range
// with checks on. With wrapping arithmetic it reaches the tree guard.
// The bookmark and journal visible after catching each panic differ.
#[test]
fn txn_range_profile() {
    for index in [usize::MAX-1,usize::MAX] {
        let mut tree=SimpleTree::default();
        let root=tree.insert(None,BoxStyle::default());
        let child=tree.insert(Some(root),BoxStyle::default());
        let mut job=LayoutReleases::default().into_job(
            1,1,tree,SolverRegistry::new(|_,_|unreachable!()));
        job.begin_txn();
        let arena=job.state.arena.clone();
        let id=arena.insert_in_space(&ConstraintSpace::default(),job.tree.deps(root),
            job.tree.hints(root),job.tree.epoch(root),Fragment{node:root,..Default::default()});
        job.state.bookmarks.keep(&arena,root,id,7);
        let panic=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            job.txn_reparent(child,root,index);
        })).unwrap_err();
        let msg=panic.downcast_ref::<&str>().copied()
            .or_else(||panic.downcast_ref::<String>().map(String::as_str)).unwrap();
        let range=job.state.bookmarks.get(&root).unwrap().dirty_range();
        println!("TXN overflow {} {range:?} {} {} {} {msg}",usize::MAX-index,
            job.state.txn.undo.len(),job.tree.parent(child)==Some(root),job.tree.turn().0);
    }
}

#[test]
fn audit_edges_override() {
    let mut style = source(vec![length(10.)], vec![GridTrackSize::Auto; 4097]);
    style.grid_container.track_limit = Some(5000);
    let mut tree = SimpleTree::default();
    let root = tree.insert(None, style);
    for start in [1, 4097] {
        let mut child = BoxStyle::default();
        child.grid_item.placement[0] = [GridLine::Line(1), GridLine::Line(2)];
        child.grid_item.placement[1] = [GridLine::Line(start), GridLine::Line(4098)];
        tree.insert(Some(root), child);
    }
    let mut job = LayoutReleases::default().into_job(1, 1, tree, registry());
    let (id, _, _) = run(&mut job, root, 4096);
    assert_eq!(job.arena().get(id).size.height.raw(), 640);
}

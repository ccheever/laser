// A parent need not be edited when its last child is removed.
#[test]
fn ce_removed_child() {
    let mut nav = Navigation::default();
    for (node, children) in [(10, vec![99]), (99, vec![])] {
        let mut row = [0; 32];
        row[0] = node;
        nav.apply(
            node,
            NavUpdate {
                row,
                pool: vec![0, 0],
                children: Some(children),
            },
        );
    }
    nav.remove(99);
    let mut sides = Sides::default();
    nav.publish(
        &ReaderProjection::default(),
        &NodeNumbers::default(),
        &mut sides,
        &BTreeSet::new(),
    )
    .unwrap();
    assert!(sides.chrome.is_empty() && sides.chrome_items.is_empty());
}

mod pair {
    include!(env!("PAIR_TEST"));
}
fn pair_vectors() {
    let source = include_str!(env!("FRAME_TEST"));
    let (_, sources) = source.split_once("for source in [").unwrap();
    for item in sources.split_once(']').unwrap().0.split(',') {
        let text = item
            .trim()
            .strip_prefix('"')
            .unwrap()
            .strip_suffix('"')
            .unwrap();
        let mut tree = SimpleTree::default();
        let root = tree.insert(None, BoxStyle::default());
        let child = tree.insert(Some(root), BoxStyle::default());
        tree.set_text(child, text.into());
        let changed = format!("{text}!");
        for value in [text, &changed] {
            let mut p = pair::Pair::new([root, child], Default::default(), value, tree.turn());
            let bytes = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
            for n in [root, child, root.anonymous_text(), child.anonymous_text()] {
                let ok = p.check_subtree(n).is_ok();
                let children = p.children(n);
                let next = children.first().map_or(0, |c| c.index + 1);
                let parent = p.parent(n).map_or(0, |k| k.index + 1);
                let (stored, version, identity) = p.text_source(n);
                assert!(version.is_none() && std::ptr::eq(identity, p.text_source(root).2));
                assert_eq!(stored, p.text(n));
                assert!(
                    p.leaf_source(n).is_none() && !p.has_measured_leaf(n) && !p.has_leaf_storage()
                );
                assert!(!p.has_unread_keywords(n) && p.paragraph_limit(n).is_none());
                println!(
                    "pair x{} {} {} {} {} {} {} {} {} {} {} x{} {} {} {}",
                    bytes(value),
                    root.generation,
                    child.generation,
                    tree.turn().0,
                    n.index,
                    n.generation,
                    p.contains(n),
                    ok,
                    children.len(),
                    next,
                    parent,
                    bytes(stored),
                    p.reads.get(),
                    p.epoch(n).0,
                    p.style(n).display as u32
                );
            }
            assert!(p.mutations().is_none());
            println!(
                "pairdrop {} {} {}",
                p.retire_slot(),
                p.retire_slot(),
                p.retire_slot()
            );
        }
    }
}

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

// Use the block consumer's chain builder and exercise every ordinary
// and anonymous key, including the measured and refusing leaf cases.
include!(env!("CHAIN_INPUTS"));
fn chain_vectors() {
    let fixture = include_str!(env!("BLOCK_TEST"));
    let sizes = fixture
        .split_once("for n in [")
        .unwrap()
        .1
        .split_once(']')
        .unwrap()
        .0;
    for n in sizes.split(',').map(|s| s.trim().parse().unwrap()) {
        let (keys, styles) = chain_styles(n);
        chain_case(keys, styles, "", Epoch(1), 0);
    }
    for kind in [1, 2] {
        let (keys, mut styles) = chain_styles(2);
        if kind == 2 {
            styles[1].size[0] = LengthValue::Keyword(SizeKeyword::Content);
        }
        chain_case(keys, styles, "", Epoch(1), kind);
    }
    let shared = format!("unused prefix{}x", " ".repeat(16_384));
    for display in [Display::Block, Display::Flex, Display::Grid] {
        for text in [
            "",
            "x",
            "wrap this paragraph across lines",
            &shared["unused prefix".len()..],
        ] {
            let (_, mut styles) = chain_styles(2);
            styles[0].display = display;
            styles[0].size = [LengthValue::Px(48.), LengthValue::Auto];
            let mut tree = SimpleTree::default();
            let root = tree.insert(None, styles[0].clone());
            let child = tree.insert(Some(root), styles[1].clone());
            tree.set_text(child, text.into());
            for s in [text, &format!("{text}!")] {
                chain_case(vec![root, child], styles.clone(), s, tree.turn(), 0);
            }
        }
    }
}
fn chain_case(keys: Vec<NodeKey>, styles: Vec<BoxStyle>, text: &str, epoch: Epoch, kind: u32) {
    let n = keys.len();
    let display = styles[0].display as u32;
    let mut p = pair::Pair::chain(keys.clone(), styles, text, epoch);
    if kind == 1 {
        p.leaf = Some(std::rc::Rc::new(LeafMetrics::fixed([
            LayoutUnit::from_raw(1024),
            LayoutUnit::from_raw(448),
        ])));
    }
    let mut hash = 0u64;
    let mut push = |v: u64| hash = hash.wrapping_mul(257).wrapping_add(v);
    for key in keys {
        for k in [key, key.anonymous_text()] {
            push(p.contains(k) as u64);
            push(match p.check_subtree(k) {
                Ok(()) => 0,
                Err(LayoutRefusal::UnlinkedSolver("content")) => 1,
                other => panic!("{other:?}"),
            });
            let children = p.children(k);
            assert!(children.len() <= 1);
            push(children.first().map_or(0, |c| c.index as u64 + 1));
            push(p.parent(k).map_or(0, |c| c.index as u64 + 1));
            push(p.style(k).display as u64);
            push(p.text(k).len() as u64);
            push(p.has_leaf_storage() as u64);
            push(p.has_measured_leaf(k) as u64);
            push(matches!(p.leaf_source(k), Some(Some(_))) as u64);
            push(p.epoch(k).0);
            push(p.reads.get() as u64);
        }
    }
    for _ in 0..=n {
        push(p.retire_slot() as u64);
    }
    println!(
        "chain {n} {kind} {display} {} {} {hash}",
        text.len(),
        epoch.0
    );
}

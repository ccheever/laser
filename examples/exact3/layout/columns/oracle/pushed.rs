// Appended to a disposable copy of stock cut.rs to exercise Pieces::child.
pub(super) fn check_pushed() -> usize {
    let mut tree = SimpleTree::default();
    let root = tree.insert(None, BoxStyle::default());
    let mut style = BoxStyle {
        display: Display::Block,
        ..Default::default()
    };
    style.column_style_mut().count = std::num::NonZeroU16::new(2);
    let node = tree.insert(Some(root), style);
    tree.insert(Some(node), BoxStyle::default());
    let stop = tree.insert(Some(root), BoxStyle::default());
    let arena = FragmentArena::default();
    let mut frag = Fragment {
        node,
        ..Default::default()
    };
    frag.size.height = U::from_raw(20);
    let fragment = arena.insert(frag);
    let ctx = StepContext {
        node: root,
        tree: &tree,
        arena: &arena,
        prior: None,
        key: None,
        child: None,
        child_proof: None,
        provisional: None,
        shaping: &[],
        inline_cache: None,
    };
    let mut count = 0;
    for (y, expected) in [
        (
            219,
            Err(refuse(
                "a nested multi-column container across a column boundary",
            )),
        ),
        (220, Ok(None)),
        (221, Ok(None)),
    ] {
        let mut pieces = Pieces {
            ctx: &ctx,
            single_row: false,
            start: U::from_raw(20),
            end: U::from_raw(220),
            stop: Some(U::from_raw(201)),
            stop_at: Some(Break {
                owner: stop,
                ordinal: 1,
                forced: false,
            }),
            after: Some(Break {
                owner: root,
                ordinal: 2,
                forced: true,
            }),
            open: &[],
            next: Vec::new(),
            inserted: Vec::new(),
            depth: 0,
            purpose: CutPurpose::PlaceDefiniteSequential,
            stop_forced: false,
            stop_perfect: false,
            first: false,
            lifted: false,
        };
        let top = U::from_raw(y);
        let c = PlacedChild {
            fragment,
            offset: point(Z, top),
        };
        assert_eq!(pieces.child(&c, (root, 0), top, Z), expected, "top {y}");
        count += 1;
    }
    arena.release(fragment);
    count
}

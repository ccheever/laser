// Compiled into two scratch unit-test targets. In stock Rust there is
// no switch at the call sites, so both readings must agree.
std::thread_local! {
    static LB_DISABLED: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
}
fn lb_disabled(route: &str) -> bool {
    LB_DISABLED.with(|active| active.get() == route)
}

#[test]
fn lb_adapter_routes() {
    macro_rules! compare {
        ($name:literal, $action:expr) => {{
            for skip in [false, true] {
                LB_DISABLED.with(|active| active.set(if skip { $name } else { "" }));
                let observed = $action;
                LB_DISABLED.with(|active| active.set(""));
                eprintln!("\nlb-route {} {} {:?}", $name, skip, observed);
            }
        }};
    }
    let u = LayoutUnit::from_raw;
    let mut tree = SimpleTree::default();
    let arena = FragmentArena::default();
    let mut style = BoxStyle { display: Display::Block, ..Default::default() };
    style.size[0] = LengthValue::Px(21.);
    let root = tree.insert(None, style.clone());
    let container = tree.insert(None, style.clone());
    let child = tree.insert(Some(container), style.clone());
    let mut sp = ConstraintSpace::default();
    sp.new_formatting_context = true;
    let key = arena.intern_space(&sp, &SubtreeDeps::default());
    let ctx = StepContext {
        prior: None, tree: &tree, arena: &arena, node: root, key: Some((key, Epoch(8))),
        child: None, child_proof: None, provisional: None, shaping: &[], inline_cache: None,
    };
    let question = QuestionKind::Layout(sp.clone());
    let band = || ExclusionRect {
        side: FloatSide::Left,
        rect: LayoutRect { x: u(8), y: u(1), width: u(17), height: u(12) },
    };
    compare!("create", bands::Bands::default().lb_ready());
    compare!("add", {
        let mut b = bands::Bands::default();
        b.add(band());
        b.edges(Z, u(10))
    });
    compare!("promoted", {
        let mut b = bands::Bands::default();
        for _ in 0..18 { b.add(band()); }
        b.lb_promoted()
    });
    let mut b = bands::Bands::default();
    b.add(band());
    compare!("next_bottom", b.next_bottom(u(3)));
    compare!("edges", b.edges(Z, u(10)));
    compare!("free", b.free(LayoutPoint::default(), Z, u(10), u(100), Direction::Ltr));
    compare!("geometry", positioned(&BoxStyle { position: Position::Absolute, ..style.clone() }));
    compare!("metrics", Metrics::new(&style, &sp, tree.calc_table()).unwrap().size);
    let measured = Metrics::new(&style, &sp, tree.calc_table()).unwrap();
    compare!("dimensions", measured.used(0, u(71)));
    compare!("trim", BlockMarginTrim::Both.resolve(&tree, container));
    compare!("intrinsics", {
        let f = MeasuredBlockFrame::new(&question);
        let v = MinMaxSizes { min_content: u(9), max_content: u(42) };
        f.intrinsic_child_contribution(&ctx, child, v).unwrap().0.max_content
    });
    compare!("empty", {
        let mut budget = Budget::new(2);
        let reply = try_answer_empty_block(&question, &ctx, &mut budget);
        (reply.is_some(), budget.spent)
    });
    let writing = Writing { mode: WritingMode::VerticalRl, ..Default::default() };
    let size = LayoutSize { width: u(100), height: u(230) };
    compare!("vertical_flow", {
        let mut pending = VecDeque::from([OutOfFlow {
            node: root, static_position: LayoutPoint { x: u(15), y: u(27) }, ..Default::default()
        }]);
        logical::finalize_vertical_flow(writing, size, &mut ChildList::default(), &mut pending, &arena, &tree);
        pending[0].static_position
    });
    compare!("vertical_overflow", logical::rebuild_vertical_overflow_and_scroll(
        writing, &style, size, &ChildList::default(), &arena, &tree,
    ).0);
}

pub(crate) fn more() {
    let u = LayoutUnit::from_raw;
    let arena = FragmentArena::default();
    for i in 0..72usize {
        let mut tree = SimpleTree::default();
        let mut s = BoxStyle {
            display: Display::Grid,
            ..Default::default()
        };
        s.writing.mode = [
            WritingMode::HorizontalTb,
            WritingMode::VerticalRl,
            WritingMode::VerticalLr,
            WritingMode::SidewaysRl,
            WritingMode::SidewaysLr,
        ][i % 5];
        if i & 1 != 0 {
            s.writing.direction = Direction::Rtl;
        }
        s.absolute_clearance = LayoutSides {
            top: u(120),
            right: u(90),
            bottom: u(7),
            left: u(32),
        };
        s.border = LayoutSides {
            top: u(20),
            right: u(9),
            bottom: u(15),
            left: u(22),
        };
        let parent = tree.insert(None, s.clone());
        let mut cs = BoxStyle {
            display: Display::Block,
            position: Position::Absolute,
            ..Default::default()
        };
        cs.inset_credit = 15;
        if i & 2 != 0 {
            cs.writing = s.writing;
        }
        for j in 0..4 {
            if i & (1 << j) != 0 {
                cs.inset[j] = LengthValue::Px(j as f32 + 0.5);
            }
            if i & (1 << (3 - j)) != 0 {
                cs.margin[j] = LengthValue::Auto;
            }
        }
        cs.grid_item.justify_self = GridAlignment::Standard(
            [
                AlignSelf::Stretch,
                AlignSelf::Center,
                AlignSelf::End,
                AlignSelf::Normal,
            ][i % 4],
        );
        let ch = tree.insert(Some(parent), cs.clone());
        let ctx = StepContext {
            prior: None,
            tree: &tree,
            arena: &arena,
            node: parent,
            key: None,
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        let kind = QuestionKind::Layout(ConstraintSpace {
            available: [Available::Definite(u(4100)), Available::Definite(u(3020))],
            ..Default::default()
        });
        let g = BoxGeometry::new(&s, &kind, tree.calc_table()).unwrap();
        let track = [
            [(i % 3 == 0).then_some(u(33)), None],
            [None, (i % 7 == 0).then_some(u(95))],
        ];
        let mut p =
            Positioned::new(&ctx, &g, [u(4000), u(3000)], ch, None, i % 3 != 0, track).unwrap();
        let mut entry = p.static_entry();
        println!(
            "capture {:?} {:?} {:?}",
            p.space,
            entry,
            p.needs_intrinsic(&cs)
        );
        p.shrink(MinMaxSizes {
            min_content: u(15),
            max_content: u(2600),
        });
        let physical = LayoutSize {
            width: u(1100),
            height: u(700),
        };
        println!("capture {:?} {:?}", p.space, p.offset(physical));
        if i % 2 == 0 {
            entry.containing_block = Some(p.containing);
        }
        let q = Positioned::new(
            &ctx,
            &g,
            [u(4100), u(3020)],
            ch,
            Some(entry),
            true,
            [[None; 2]; 2],
        )
        .unwrap();
        println!(
            "capture {:?} {:?} {:?} {:?}",
            q.space,
            q.needs_intrinsic(&cs),
            q.static_entry(),
            q.offset(physical)
        );
    }
}

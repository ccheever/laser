#[cfg(test)]
mod leaf_seeds {
    use super::*;
    struct Source(u32);
    impl MeasureLeaf for Source {
        fn natural_block_is_final(&self) -> bool {
            true
        }
        fn measure(&self, k: [Option<U>; 2]) -> Result<LeafMetrics, LeafFailure> {
            let v = U::from_raw;
            let mut m = LeafMetrics::fixed([k[0].unwrap_or(v(80)), k[1].unwrap_or(v(20))]);
            m.contributions[0] = MinMaxSizes {
                min_content: v(35),
                max_content: v(80),
            };
            m.contributions[1] = MinMaxSizes {
                min_content: v(20),
                max_content: v(20),
            };
            m.baseline = Some(v(15));
            match self.0 {
                1 => m.has_natural_size = false,
                2 => m.ratio = Some(2.0),
                3 => m.contributions[1].min_content = v(1),
                4 => m.size[0] = v(81),
                5 => return Err(LeafFailure::Unavailable),
                6 => m.baseline = None,
                7 => m.baseline = Some(v(16)),
                _ => (),
            }
            Ok(m)
        }
    }
    #[test]
    fn public_cache() {
        let mut tree = SimpleTree::default();
        let node = tree.insert(None, BoxStyle::default());
        let v = |x| Some(U::from_raw(x));
        for tag in 0..8 {
            let mut m = Pages::default();
            for (env, w, h) in [
                (0, None, v(15)),
                (0, None, v(15)),
                (0, None, v(16)),
                (0, None, None),
                (0, v(80), None),
                (0, v(79), None),
                (0, v(79), v(9)),
                (0, v(90), v(5)),
                (1, v(90), None),
                (1, v(90), None),
                (1, None, None),
            ] {
                let _ = measure_leaf_cached(
                    &tree,
                    node,
                    &Source(tag),
                    EnvRevision(env),
                    [w, h],
                    &mut m,
                );
            }
            tree.begin_turn();
            tree.touch(node);
            let _ = measure_leaf_cached(
                &tree,
                node,
                &Source(tag),
                EnvRevision(1),
                [None, None],
                &mut m,
            );
        }
    }
}
#[cfg(test)]
mod more_frames {
    use super::*;
    struct Echo(LeafMetrics);
    impl MeasureLeaf for Echo {
        fn natural_block_is_final(&self) -> bool {
            true
        }
        fn measure(&self, known: [Option<U>; 2]) -> Result<LeafMetrics, LeafFailure> {
            self.0.measure(known)
        }
    }
    #[test]
    fn sizing_seeds() {
        use LengthValue::{Keyword, Percent, Px};
        use SizeKeyword::{Content, FitContent, MaxContent, MinContent, Stretch};
        let u = U::from_raw;
        for i in 0..125 {
            let mut s = BoxStyle::default();
            let mut space = ConstraintSpace::default();
            space.available = [Available::Definite(u(1200)), Available::Definite(u(600))];
            space.margin_strut = MarginStrut {
                positive: u(33),
                negative: u(-4),
            };
            let mut m = LeafMetrics::fixed([u(768), u(448)]);
            m.contributions[0].min_content = u(40);
            m.baseline = Some(u(100));
            let mut intrinsic = false;
            if i < 17 {
                s.leaf_sizing = LeafSizing::Replaced {
                    ratio_from_host: i != 5,
                };
                m.ratio = Some(768. / 448.);
                s.padding = [Px(1.), Px(2.), Px(3.), Px(4.)];
                s.border = LayoutSides {
                    left: u(30),
                    right: u(20),
                    top: u(10),
                    bottom: u(12),
                };
            }
            match i {
                0 => s.size[0] = Px(14.),
                1 => s.size[1] = Px(10.),
                2 => s.max_size[1] = Px(3.),
                3 => {
                    s.min_size[1] = Keyword(MinContent);
                    s.size[0] = Keyword(FitContent);
                }
                4 => {
                    m.has_natural_size = false;
                    s.size = [Keyword(MaxContent), Keyword(FitContent)];
                }
                5 => {
                    s.aspect_ratio = Some(AspectRatio::new(4., 3.));
                    s.box_sizing = BoxSizing::BorderBox;
                    s.size[0] = Px(13.);
                }
                6 => {
                    s.writing.mode = WritingMode::VerticalRl;
                    s.size[1] = Px(7.);
                }
                7 => {
                    s.writing.mode = WritingMode::VerticalLr;
                    s.size[0] = Px(9.);
                }
                8 => {
                    s.size[0] = Percent(0.5);
                    s.min_size[0] = Percent(0.25);
                    intrinsic = true;
                }
                9 => {
                    s.size[0] = Percent(0.5);
                    m.has_natural_size = false;
                    intrinsic = true;
                }
                10 => {
                    s.max_size[0] = Percent(0.5);
                    s.min_size[0] = Px(3.);
                    intrinsic = true;
                }
                11 => {
                    m.has_natural_size = false;
                    intrinsic = true;
                }
                12 => {
                    m.has_natural_size = false;
                    s.max_size[1] = Keyword(MaxContent);
                }
                13 => {
                    s.position = Position::Absolute;
                    s.min_size[1] = Keyword(MinContent);
                    space.fixed = [
                        Some((u(900), Definite(true))),
                        Some((u(300), Definite(false))),
                    ];
                }
                14 => {
                    s.size[0] = Keyword(MinContent);
                    s.max_size[0] = Keyword(FitContent);
                }
                15 => {
                    s.size[1] = Keyword(MaxContent);
                    s.min_size[0] = Keyword(FitContent);
                }
                16 => {
                    s.min_size[0] = Px(3.);
                    s.max_size[0] = Px(1.);
                    s.box_sizing = BoxSizing::BorderBox;
                    intrinsic = true;
                }
                17 => s.aspect_ratio = Some(AspectRatio::new(f32::NAN, 1.)),
                18 => s.aspect_ratio = Some(AspectRatio::new(f32::INFINITY, 1.)),
                19 => {
                    s.aspect_ratio = Some(AspectRatio::new(4., 1.));
                    s.size[0] = Px(3.);
                }
                20 => {
                    s.position = Position::Fixed;
                    s.inset = [Px(1.); 4];
                }
                21 => {
                    s.leaf_sizing = LeafSizing::Button;
                    s.aspect_ratio = Some(AspectRatio::new(4., 1.));
                }
                22 => {
                    s.overflow = [Overflow::Scroll, Overflow::Clip];
                    s.scrollbar_gutter.left = u(30);
                    s.size[0] = Px(10.);
                }
                23 => {
                    s.size = [Keyword(Stretch); 2];
                    space.percent_basis = [Some(u(720)), Some(u(540))];
                    s.margin = [Px(1.); 4];
                }
                24 => s.size[1] = Keyword(Content),
                25 => s.max_size[0] = Px(f32::NAN),
                26 => s.min_size[1] = Percent(f32::INFINITY),
                27 => s.padding[2] = Px(f32::NAN),
                28 => space.new_formatting_context = true,
                29 => space.bfc_offset = Some(LayoutPoint { x: u(10), y: u(41) }),
                30 => space.fixed[1] = Some((u(120), Definite(false))),
                31 => space.fixed[1] = Some((u(120), Definite(true))),
                32 => {
                    space.available[0] = Available::MinContent;
                    s.max_size[1] = Px(4.);
                }
                33 => {
                    space.available[0] = Available::MinContent;
                    s.overflow[0] = Overflow::Auto;
                }
                34 => s.max_size[1] = Px(2.),
                35 => s.leaf_sizing = LeafSizing::BlockText,
                36 => {
                    s.leaf_sizing = LeafSizing::BlockText;
                    s.float = FloatSide::Left;
                }
                37 => {
                    s.leaf_sizing = LeafSizing::Block { em: [3, 2] };
                    space.ignore_own_size[0] = true;
                }
                38 => {
                    s.leaf_sizing = LeafSizing::BlockText;
                    s.size[0] = Px(f32::NAN);
                }
                39 => s.leaf_sizing = LeafSizing::Block { em: [1, 3] },
                44 => s.leaf_sizing = LeafSizing::Button,
                45 => {
                    s.size[0] = Px(10.);
                    s.max_size[1] = Px(1.);
                }
                46 => {
                    s.size[0] = Percent(f32::NAN);
                }
                47 => {
                    s.min_size[0] = Keyword(Content);
                }
                48 => {
                    s.max_size[1] = Percent(f32::INFINITY);
                }
                49 => {
                    s.size[0] = Keyword(FitContent);
                    s.leaf_sizing = LeafSizing::Replaced {
                        ratio_from_host: false,
                    };
                    space.available[0] = Available::Definite(u(355));
                }
                50 => {
                    s.leaf_sizing = LeafSizing::Replaced {
                        ratio_from_host: true,
                    };
                    m.ratio = Some(1.7);
                    s.size[1] = Keyword(MaxContent);
                    m.contributions[1].max_content = u(600);
                }
                51 => {
                    s.leaf_sizing = LeafSizing::Block { em: [1, 1] };
                }
                52 => {
                    s.leaf_sizing = LeafSizing::Replaced {
                        ratio_from_host: true,
                    };
                    s.size[0] = Keyword(MaxContent);
                    m.has_natural_size = false;
                    m.ratio = Some(1.5);
                }
                53 => {
                    s.leaf_sizing = LeafSizing::Block { em: [2, 1] };
                    s.size[0] = Px(f32::NAN);
                    space.ignore_own_size[0] = true;
                }
                54 => {
                    s.leaf_sizing = LeafSizing::BlockText;
                    s.size[0] = Px(f32::NAN);
                    space.ignore_own_size[0] = true;
                }
                55 => {
                    s.leaf_sizing = LeafSizing::BlockText;
                    s.size[0] = Px(f32::NAN);
                    s.aspect_ratio = Some(AspectRatio::new(1., 1.));
                }
                56 | 57 => {
                    s.leaf_sizing = LeafSizing::Replaced {
                        ratio_from_host: true,
                    };
                    m.ratio = Some(2.);
                    m.has_natural_size = false;
                    s.min_size[1] = Keyword(MaxContent);
                    s.size[0] = Keyword(MinContent);
                    if i == 57 {
                        space.available[0] = Available::MaxContent;
                    }
                }
                58 | 59 => {
                    s.leaf_sizing = LeafSizing::Replaced {
                        ratio_from_host: true,
                    };
                    s.min_size[0] = Keyword(MinContent);
                    s.size[0] = Keyword(FitContent);
                    if i == 58 {
                        space.available[0] = Available::MinContent;
                    } else {
                        s.size[1] = Px(2.);
                        m.ratio = Some(2.);
                    }
                }
                60 => {
                    s.leaf_sizing = LeafSizing::Replaced {
                        ratio_from_host: true,
                    };
                    s.min_size[0] = Px(18.);
                    s.max_size[0] = Percent(0.1);
                    s.box_sizing = BoxSizing::BorderBox;
                    s.padding = [Px(1.); 4];
                    intrinsic = true;
                }
                61 => {
                    s.leaf_sizing = LeafSizing::Replaced {
                        ratio_from_host: true,
                    };
                    s.size[0] = Percent(0.8);
                    s.min_size[0] = Percent(0.1);
                    m.ratio = Some(2.25);
                    intrinsic = true;
                }
                62 | 63 => {
                    s.leaf_sizing = LeafSizing::Replaced {
                        ratio_from_host: true,
                    };
                    s.min_size[1] = Keyword(MaxContent);
                    space.fixed[1] = Some((u(90), Definite(true)));
                    if i == 63 {
                        s.position = Position::Fixed;
                    }
                }
                64 => {
                    space.available[0] = Available::MinContent;
                    s.max_size[1] = Px(2.);
                    s.overflow[1] = Overflow::Hidden;
                }
                65 => {
                    s.writing.mode = WritingMode::SidewaysRl;
                    s.padding = [Px(1.), Px(2.), Px(3.), Px(4.)];
                }
                66 => {
                    s.writing.mode = WritingMode::SidewaysLr;
                    s.padding = [Px(1.), Px(2.), Px(3.), Px(4.)];
                }
                67 | 68 => {
                    s.leaf_sizing = LeafSizing::Block {
                        em: if i == 67 { [1, 0] } else { [0, 1] },
                    };
                }
                69 | 70 => {
                    s.leaf_sizing = LeafSizing::Replaced {
                        ratio_from_host: true,
                    };
                    m.ratio = Some(2.);
                    m.has_natural_size = false;
                    s.max_size[1] = Keyword(MinContent);
                    if i == 70 {
                        s.size[1] = Keyword(FitContent);
                    }
                }
                71 => {
                    space.fixed[0] = Some((u(112), Definite(true)));
                    s.leaf_sizing = LeafSizing::BlockText;
                    s.size[0] = Px(f32::NAN);
                }
                72 | 73 => {
                    s.leaf_sizing = LeafSizing::Button;
                    s.padding[0] = Px(f32::INFINITY);
                    s.size[0] = Px(f32::NAN);
                    s.aspect_ratio = Some(AspectRatio::new(f32::NAN, 1.));
                }
                // Border-box minima distinguish literal zero on *both* axes
                // from a resolved or rounded zero on either one.
                74..=84 => {
                    space = ConstraintSpace::default();
                    let edge = if i == 78 { -100 } else { -6400 };
                    m = LeafMetrics::fixed([u(-edge / 2); 2]);
                    s.box_sizing = BoxSizing::BorderBox;
                    s.border = LayoutSides {
                        left: u(edge),
                        right: u(edge),
                        top: u(edge),
                        bottom: u(edge),
                    };
                    s.min_size[0] = Px(0.);
                    match i {
                        75 => s.min_size = [Px(-0.), Px(0.)],
                        76 => s.min_size = [LengthValue::Auto, Px(0.)],
                        77 => {
                            s.min_size[1] = Px(0.);
                            space.fixed[0] = Some((u(640), Definite(true)));
                        }
                        79 => s.min_size[1] = Px(1.),
                        80 => s.box_sizing = BoxSizing::ContentBox,
                        81 => s.max_size = [Px(0.); 2],
                        82 => s.min_size[0] = Px(0.0001),
                        83 => s.min_size[1] = Px(-0.0001),
                        84 => {
                            space.percent_basis[0] = Some(u(0));
                            s.min_size[0] = Percent(0.);
                        }
                        _ => (),
                    }
                }
                85..=90 => {
                    space = ConstraintSpace::default();
                    m = LeafMetrics::fixed([u(640); 2]);
                    let big = u(i32::MAX / 2 + 10);
                    match i {
                        85 | 86 => {
                            s.border = LayoutSides {
                                left: big,
                                right: big,
                                top: big,
                                bottom: big,
                            };
                            if i == 86 {
                                s.leaf_sizing = LeafSizing::Block { em: [255; 2] };
                            }
                        }
                        87 => {
                            s.padding = [Px(3e7); 4];
                            s.border.left = U::MIN;
                            s.border.right = U::MIN;
                        }
                        88 => {
                            m = LeafMetrics::fixed([u(640), u(i32::MAX)]);
                            m.baseline = Some(u(i32::MAX));
                            s.border.top = u(1);
                        }
                        89 => {
                            s.scrollbar_gutter.top = u(i32::MAX);
                            s.border.top = u(1);
                        }
                        _ => {
                            s.padding = [Px(100.); 4];
                            s.border.top = u(6400);
                            m.baseline = Some(u(i32::MAX - 10));
                        }
                    }
                }
                91..=93 => {
                    space = ConstraintSpace::default();
                    space.available[0] = Available::MinContent;
                    m.contributions[0].min_content = u(200);
                    match i {
                        91 => s.size[0] = Keyword(Stretch),
                        92 => s.min_size[0] = Keyword(Stretch),
                        _ => s.max_size[0] = Keyword(Stretch),
                    }
                }
                94 => {
                    space = ConstraintSpace::default();
                    s.leaf_sizing = LeafSizing::Replaced {
                        ratio_from_host: false,
                    };
                    s.size[0] = Percent(0.5);
                    s.min_size[0] = Percent(0.25);
                    s.aspect_ratio = Some(AspectRatio::new(3., 7.));
                    m.has_natural_size = false;
                    m.contributions[0] = MinMaxSizes {
                        min_content: u(0),
                        max_content: u(101),
                    };
                    intrinsic = true;
                }
                95..=98 => {
                    // With a preferred ratio and a known block size, transfer
                    // wins over the positioned inline offer.
                    s.position = Position::Absolute;
                    s.inset = [Px(1.); 4];
                    if i & 1 == 0 {
                        s.size[1] = Px(3.);
                    }
                    if i <= 96 {
                        s.aspect_ratio = Some(AspectRatio::new(3., 2.));
                    }
                }
                99..=102 => {
                    s.aspect_ratio = Some(AspectRatio::new(3., 2.));
                    s.aspect_ratio_content_box = i & 1 == 0;
                    if i > 100 {
                        s.box_sizing = BoxSizing::BorderBox;
                    }
                    s.size[0] = Px(12.);
                    s.padding = [Px(1.); 4];
                }
                103..=105 => {
                    // Non-replaced content skips keyword resolution.
                    match i {
                        103 => s.size[0] = Keyword(MinContent),
                        104 => s.min_size[0] = Keyword(FitContent),
                        _ => s.max_size[0] = Keyword(FitContent),
                    }
                    space.available[0] = Available::Definite(u(300));
                }
                106..=111 => {
                    // A hidden axis establishes a scroll container, even
                    // with negative gutters. Clip and visible do not.
                    use Overflow::{Auto, Clip, Hidden, Scroll, Visible};
                    space = ConstraintSpace::default();
                    m = LeafMetrics::fixed([u(3200); 2]);
                    s.scrollbar_gutter.left = u(-50);
                    s.scrollbar_gutter.top = u(-50);
                    s.overflow = match i {
                        106 => [Hidden, Hidden],
                        107 => [Hidden, Visible],
                        108 => [Clip, Hidden],
                        109 => [Clip, Visible],
                        110 => [Auto, Clip],
                        _ => [Visible, Scroll],
                    };
                }
                112..=116 => {
                    // A ratio-only block keyword starts at the inline
                    // offer, or zero when neither offer nor width is known.
                    space = ConstraintSpace::default();
                    s.leaf_sizing = LeafSizing::Replaced {
                        ratio_from_host: false,
                    };
                    s.aspect_ratio = Some(AspectRatio::new(1., 4.));
                    s.min_size[1] = Keyword(MinContent);
                    m = LeafMetrics::fixed([u(0); 2]);
                    m.has_natural_size = false;
                    match i {
                        113 => space.available[0] = Available::Definite(u(0)),
                        114 => space.available[0] = Available::Definite(u(1)),
                        115 => space.fixed[0] = Some((u(1), Definite(true))),
                        116 => space.available[0] = Available::MinContent,
                        _ => (),
                    }
                }
                117..=120 => {
                    // Fixed, positioned auto sizes can be clamped again
                    // after the other axis supplies the intrinsic minimum.
                    space = ConstraintSpace::default();
                    s.position = Position::Absolute;
                    s.leaf_sizing = LeafSizing::Replaced {
                        ratio_from_host: false,
                    };
                    s.aspect_ratio = Some(AspectRatio::new(1., 1.));
                    let axis = usize::from(i >= 119);
                    s.min_size[axis] = Keyword(MinContent);
                    if i % 2 == 0 {
                        s.size[axis] = Px(2.);
                    }
                    space.fixed[axis] = Some((u(100), Definite(true)));
                    space.fixed[1 - axis] = Some((u(300), Definite(true)));
                }
                121..=124 => {
                    space = ConstraintSpace::default();
                    s.leaf_sizing = LeafSizing::Replaced {
                        ratio_from_host: false,
                    };
                    s.min_size[0] = Px((i - 122) as f32 / 64.);
                    s.aspect_ratio = Some(AspectRatio::new(1., 1.));
                    intrinsic = true;
                }
                43 => {
                    space.available[0] = Available::MinContent;
                    m.ratio = Some(1.655);
                }
                _ => (),
            }
            let mut tree = SimpleTree::default();
            let node = tree.insert(None, s);
            if matches!(i, 44 | 51 | 67 | 68 | 72 | 73) {
                let mut text = TextStyle::default();
                if matches!(i, 44 | 72 | 73) {
                    text.properties_mut().tab_size = Some(TabSize::Spaces(3.));
                } else {
                    text.font.size = if i == 51 { f32::NAN } else { f32::INFINITY };
                }
                tree.set_text_style(node, text);
            }
            let echo = Rc::new(Echo(m));
            tree.set_measured_leaf(node, tree.epoch(node), Some(echo.clone()))
                .unwrap();
            if i == 40 || i == 73 {
                tree.insert(Some(node), BoxStyle::default());
            }
            if i == 41 {
                tree.set_text(node, "text".into());
            }
            let mut copy = space;
            let _ = apply_block_offer(&tree, node, &mut copy);
            let arena = FragmentArena::default();
            let id = arena.intern_space(&space, &SubtreeDeps::default());
            let epoch = tree.epoch(node);
            let ctx = StepContext {
                tree: &tree,
                node,
                arena: &arena,
                key: Some((id, epoch)),
                prior: None,
                child: None,
                child_proof: None,
                provisional: None,
                shaping: &[],
                inline_cache: None,
            };
            let mut cache = Pages::default();
            let source: Option<&dyn MeasureLeaf> = if i == 42 { None } else { Some(echo.as_ref()) };
            for _ in 0..2 {
                let _ = answer(
                    source,
                    &space,
                    intrinsic,
                    &ctx,
                    epoch,
                    Some(&mut cache),
                    &mut Budget::new(1),
                );
            }
            let _ = answer(
                source,
                &space,
                intrinsic,
                &ctx,
                Epoch(0),
                None,
                &mut Budget::new(1),
            );
        }
    }
}

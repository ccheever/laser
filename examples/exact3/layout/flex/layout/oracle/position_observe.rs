#[test]
fn absolute_phases() {
    let mut seed = 47631u32;
    for i in 0..1660 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut t = SimpleTree::default();
        let mut p = BoxStyle {
            display: Display::Flex,
            ..Default::default()
        };
        p.writing.mode = [
            WritingMode::HorizontalTb,
            WritingMode::VerticalRl,
            WritingMode::VerticalLr,
            WritingMode::SidewaysLr,
            WritingMode::SidewaysRl,
        ][i % 5];
        if i & 4 != 0 {
            p.writing.direction = Direction::Rtl;
        }
        p.justify_content = [
            JustifyContent::Center,
            JustifyContent::FlexStart,
            JustifyContent::SpaceBetween,
            JustifyContent::SpaceAround,
            JustifyContent::End,
            JustifyContent::Start,
        ][(i / 5) % 6];
        p.flex_direction = [
            FlexDirection::Column,
            FlexDirection::Row,
            FlexDirection::RowReverse,
            FlexDirection::ColumnReverse,
        ][i % 4];
        p.flex_wrap = if i % 3 == 0 {
            FlexWrap::WrapReverse
        } else {
            FlexWrap::Nowrap
        };
        p.align_items = [
            AlignItems::Baseline,
            AlignItems::LastBaseline,
            AlignItems::Center,
            AlignItems::FlexStart,
            AlignItems::End,
        ][(i / 6) % 5];
        p.absolute_clearance = LayoutSides {
            left: U::from_raw(3),
            right: U::from_raw(5),
            top: U::from_raw(11),
            bottom: U::from_raw(13),
        };
        p.border = LayoutSides {
            left: U::from_raw(4),
            right: U::from_raw(10),
            top: U::from_raw(7),
            bottom: U::from_raw(9),
        };
        p.padding = [LengthValue::Px(0.5); 4];
        if i % 3 == 1 {
            p.overflow = [Overflow::Scroll; 2];
        }
        if i % 7 != 0 {
            p.position = Position::Relative;
        }
        let node = t.insert(None, p.clone());
        let mut s = BoxStyle {
            display: Display::Block,
            position: Position::Absolute,
            ..Default::default()
        };
        if i % 8 == 0 {
            s.position = Position::Fixed;
        }
        if i % 11 == 0 {
            s.align_self = AlignSelf::End;
        }
        if i % 3 == 2 {
            s.writing = p.writing;
        }
        if i % 2 == 0 {
            s.size[0] = LengthValue::Px(1.25);
        }
        if i % 9 == 0 {
            s.inset = [LengthValue::Percent(0.125); 4];
        }
        if i % 4 == 2 {
            s.overflow = [Overflow::Hidden; 2];
        }
        if i >= 480 {
            let alignments = [
                GridAlignment::Standard(AlignSelf::Auto),
                GridAlignment::Standard(AlignSelf::Center),
                GridAlignment::Safe(AlignSelf::End),
                GridAlignment::Standard(AlignSelf::Stretch),
                GridAlignment::SelfStart { safe: true },
                GridAlignment::SelfEnd { safe: false },
                GridAlignment::Left { safe: false },
                GridAlignment::Right { safe: true },
                GridAlignment::Standard(AlignSelf::End),
            ];
            s.grid_item.justify_self = alignments[(seed as usize) % alignments.len()];
            s.grid_item.align_self = alignments[(seed as usize >> 16) % alignments.len()];
            s.inset_credit = (seed >> 24) as u8;
            for j in 0..4 {
                if i % 4 == 1 || seed & (1 << j) != 0 {
                    s.inset[j] = LengthValue::Px((j + 1) as f32 * 0.125);
                }
                s.margin[j] = if seed & (64 << j) == 0 {
                    LengthValue::Auto
                } else {
                    LengthValue::Px(j as f32 * 0.25)
                };
                s.padding[j] = LengthValue::Percent(j as f32 * 0.125);
            }
            if i % 11 == 1 {
                s.size[0] = LengthValue::Keyword(SizeKeyword::FitContent);
            }
            if i % 17 == 0 {
                s.min_size[1] = LengthValue::Keyword(SizeKeyword::MaxContent);
            }
            if i % 7 == 2 {
                s.leaf_sizing = LeafSizing::Replaced {
                    ratio_from_host: false,
                };
            }
            if i % 5 == 0 {
                s.aspect_ratio = Some(AspectRatio::new(1., 1.));
            }
            if i % 23 == 3 {
                s.inset[1] = LengthValue::Px(f32::NAN);
            }
            if i % 6 == 0 {
                s.min_size[0] = LengthValue::Px(1.);
                s.max_size[1] = LengthValue::Px(2.);
            }
        }
        if i >= 1320 {
            let aligns = [
                AlignSelf::Start,
                AlignSelf::FlexStart,
                AlignSelf::FlexEnd,
                AlignSelf::Baseline,
                AlignSelf::LastBaseline,
                AlignSelf::End,
                AlignSelf::Center,
                AlignSelf::Stretch,
            ];
            let alignment = GridAlignment::Standard(aligns[i % 8]);
            s.grid_item.justify_self = alignment;
            s.grid_item.align_self = alignment;
            s.leaf_sizing = LeafSizing::Intrinsic;
            s.size = [LengthValue::Auto; 2];
            s.min_size = [LengthValue::Auto; 2];
            s.max_size = [LengthValue::Auto; 2];
            s.inset = [LengthValue::Px(0.125); 4];
            s.margin = [LengthValue::Px(0.25); 4];
            if i % 8 == 7 {
                match (i / 8) % 4 {
                    0 => s.padding[3] = LengthValue::Px(f32::NAN),
                    1 => s.min_size[0] = LengthValue::Percent(f32::NAN),
                    2 => s.max_size[1] = LengthValue::Px(f32::NAN),
                    _ => (),
                }
            }
        }
        if i >= 1580 {
            for j in 0..4 {
                let id = t.calc.insert(CalcExpression {
                    px: (j as f64 + 1.) / 8.,
                    fraction: (j as f64 + 1.) / 16.,
                    percent: Default::default(),
                });
                s.inset[j] = LengthValue::Calc(id);
            }
        }
        s.border = p.border;
        let k = t.insert(Some(node), s.clone());
        let arena = FragmentArena::default();
        let mut ctx = StepContext {
            prior: None,
            node,
            arena: &arena,
            tree: &t,
            key: Some((SpaceId::default(), t.epoch(node))),
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        let mut space = ConstraintSpace::default();
        space.layout_root = i % 3 == 0;
        let mut v = Layout::new_with_scratch(
            node,
            &p,
            space,
            &ctx,
            false,
            None,
            BoxChildren::new(node),
            Default::default(),
        )
        .unwrap();
        v.main = U::from_raw((seed % 345) as i32);
        v.cross = U::from_raw((seed >> 17) as i32 % 223);
        v.descendants = 17;
        v.i = i;
        v.position(k, &ctx, &p);
        if i % 13 == 1 {
            v.extras().pending_oof[0].containing_block = Some(PositioningContainer {
                padding_box: LayoutRect {
                    x: U::from_raw(31),
                    y: U::from_raw(33),
                    width: v.main,
                    height: v.cross,
                },
                writing: p.writing,
            });
        }
        v.phase = Phase::ResolvePositioned;
        let mut f = Fragment {
            node: k,
            size: LayoutSize {
                width: U::from_raw((seed % 123) as i32),
                height: U::from_raw((seed % 66) as i32),
            },
            overflow: LayoutRect {
                x: U::from_raw(-12),
                y: U::from_raw(-22),
                width: U::from_raw(152),
                height: U::from_raw(210),
            },
            ..Default::default()
        };
        if i % 5 != 1 {
            let e = *v.extras().pending_oof.front().unwrap();
            f.out_of_flow = vec![e].into_boxed_slice();
        }
        let id = arena.insert(f);
        for _ in 0..3 {
            match v.resolve_positioned(&ctx, &p) {
                Some(FrameStep::Ask(question)) => {
                    ctx.child = Some(Ok(match question.kind {
                        QuestionKind::Intrinsic(_) => FrameAnswer::Intrinsic(MinMaxSizes {
                            min_content: U::from_raw(18),
                            max_content: U::from_raw(119),
                        }),
                        QuestionKind::Layout(_) => FrameAnswer::Layout(id),
                        _ => unreachable!(),
                    }))
                }
                _ => break,
            }
        }
        if matches!(v.phase, Phase::PositionedDescendants) {
            assert!(v.forward_descendant(&ctx));
            assert!(!v.forward_descendant(&ctx));
        }
        drop(v);
        arena.release(id);
    }
}

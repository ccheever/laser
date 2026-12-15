// The frame lends typed objects only for the duration of one decision.
use super::*;
use gd_native::frame::ffi as k;
fn narrow(raw: i64) -> LayoutUnit {
    LayoutUnit::from_raw(raw.try_into().unwrap())
}

impl GridFrame {
    pub(crate) fn position_next(
        &mut self,
        ctx: &StepContext<'_>,
    ) -> Result<Option<FrameStep>, UnitDiagnostic> {
        let place = self.placement.as_ref().unwrap();
        let direct = place.out_of_flow.get(self.index).copied();
        let (node, inherited) = match k::gd_frame_next(
            direct.is_some() as u32,
            (!self.positioned.is_empty()) as u32,
        )
        .unwrap()
        {
            1 => {
                transition(
                    &mut self.phase,
                    &mut self.index,
                    11,
                    0,
                    place.out_of_flow.len(),
                    false,
                );
                (direct.unwrap(), None)
            }
            2 => {
                let e = self.positioned.pop_front().unwrap();
                (e.node, Some(e))
            }
            3 => {
                transition(&mut self.phase, &mut self.index, 9, 0, 0, false);
                return Ok(None);
            }
            _ => unreachable!(),
        };
        let g = self.geometry.as_ref().unwrap();
        let size = self.logical_size();
        let style = ctx.tree.style(node);
        let root = matches!(&self.kind, QuestionKind::Layout(s) | QuestionKind::Measure(s) if s.layout_root);
        let facts = [
            inherited.is_some() as i64,
            inherited.is_some_and(|e| e.containing_block.is_some()) as i64,
            (ctx.tree.style(ctx.node).position != Position::Static) as i64,
            (style.position == Position::Fixed) as i64,
            root as i64,
            ctx.tree.parent(ctx.node).is_none() as i64,
            (style.position == Position::Absolute) as i64,
        ];
        let mut r = [0; 3];
        match k::gd_frame_contain(&facts, &mut r).unwrap() {
            2 => {
                self.out_of_flow.push(inherited.unwrap());
                return Ok(None);
            }
            1 => {}
            _ => unreachable!(),
        }
        let mut edges = [[None; 2]; 2];
        if r[2] != 0 {
            for axis in 0..2 {
                let lines = place.positioned_lines(axis, style.grid_item.placement[axis]);
                let sizing = self.axes[axis].as_ref().unwrap();
                for side in 0..2 {
                    edges[axis][side] = lines[side]
                        .and_then(|line| sizing.positioned_edge(line, side == 0))
                        .map(|v| v + g.start[axis]);
                }
            }
        }
        let position = Positioned::new(ctx, g, size, node, inherited, r[0] != 0, edges)?;
        match k::gd_frame_ask(
            r[1] as u32,
            position.needs_intrinsic(style) as u32,
            matches!(self.kind, QuestionKind::Measure(_)) as u32,
        )
        .unwrap()
        {
            1 => {
                self.out_of_flow.push(position.static_entry());
                Ok(None)
            }
            2 => {
                let sp = &position.space;
                let kind = QuestionKind::Intrinsic(IntrinsicInput {
                    writing: sp.writing,
                    epoch: ctx.tree.epoch(node),
                    env: sp.env,
                    percent_basis: sp.percent_basis,
                    definite_block: sp.fixed[1].map(|(size, _)| size),
                    ignore_preferred_inline_size: false,
                    ignore_inline_bounds: false,
                });
                self.pending = Some(Pending::PositionedIntrinsic(position));
                Ok(Some(Self::child_question(ctx, node, kind)))
            }
            3 | 4 => Ok(Some(self.ask_positioned(ctx, position))),
            _ => unreachable!(),
        }
    }
    pub(crate) fn ask_positioned(
        &mut self,
        ctx: &StepContext<'_>,
        position: Positioned,
    ) -> FrameStep {
        let kind = match k::gd_frame_ask(1, 0, matches!(self.kind, QuestionKind::Measure(_)) as u32)
            .unwrap()
        {
            3 => QuestionKind::Measure(position.space.clone()),
            4 => QuestionKind::Layout(position.space.clone()),
            _ => unreachable!(),
        };
        let step = Self::child_question(ctx, position.node, kind);
        self.pending = Some(Pending::PositionedLayout(position));
        step
    }

    pub(crate) fn place_child(
        &mut self,
        ctx: &StepContext<'_>,
        index: usize,
    ) -> Result<(), UnitDiagnostic> {
        let style = ctx.tree.style(self.item(index).node);
        let id = self.laid_out[index].id;
        let (sz, lines, ov, oof) = ctx.arena.with(id, |f| {
            (
                f.size,
                f.baselines,
                f.overflow_for_parent(style),
                !f.out_of_flow.is_empty(),
            )
        });
        let a = projection(self, index, sz, lines, style);
        let mut r = [0; 12];
        assert_eq!(k::gd_frame_flow(&a, &mut r).unwrap(), 1);
        self.baselines.first = Some(((r[2] as usize, r[3] as usize), narrow(r[4])));
        self.baselines.last = Some(((r[5] as usize, r[6] as usize), narrow(r[7])));
        let flow = LayoutPoint {
            x: narrow(r[0]),
            y: narrow(r[1]),
        };
        let g = self.geometry.as_ref().unwrap();
        if style.position == Position::Relative {
            let d = relative_offset(
                style.inset,
                self.laid_out[index].geometry.size.map(Some),
                g.writing,
                ctx.tree.calc_table(),
            )?;
            assert_eq!(
                k::gd_frame_translate(&mut r, d.x.raw(), d.y.raw()).unwrap(),
                1
            );
        }
        let offset = LayoutPoint {
            x: narrow(r[0]),
            y: narrow(r[1]),
        };
        if let Some(sc) = &mut self.scroll_content {
            sc.include_flow(
                flow,
                sz,
                sides(core::array::from_fn(|i| narrow(r[8 + i]))),
                g.padding,
                scroll_flags(g.writing),
            );
        }
        self.place_fragment_with(ctx, id, offset, ov, sz, oof, true, true);
        self.laid_out_held_from = index + 1;
        Ok(())
    }

    pub(crate) fn publish(&mut self, ctx: &StepContext<'_>) {
        let g = self.geometry.as_ref().unwrap();
        let a = publication(self);
        let mut result = [0; 8];
        assert_eq!(k::gd_frame_publish(&a, &mut result).unwrap(), 1);
        let size = LayoutSize {
            width: narrow(result[0]),
            height: narrow(result[1]),
        };
        let proof = match result[2] {
            0 => HeightProof::Definite,
            1 => HeightProof::Measured,
            2 => HeightProof::Unproved,
            _ => unreachable!(),
        };
        let style = ctx.tree.style(ctx.node);
        if result[3] != 0 {
            if let Some(sc) = &mut self.scroll_content {
                sc.include_flow(
                    LayoutPoint {
                        x: narrow(result[4]),
                        y: narrow(result[5]),
                    },
                    LayoutSize {
                        width: narrow(result[6]),
                        height: narrow(result[7]),
                    },
                    LayoutSides::default(),
                    g.padding,
                    scroll_flags(g.writing),
                );
            }
        }
        let scroll = self
            .scroll_content
            .and_then(|sc| sc.finish(style, size, Self::scroll_axes(style)));
        let frag = Fragment {
            node: ctx.node,
            key: ctx.key.expect("grid layout has a space key"),
            size,
            proof,
            children: core::mem::take(&mut self.children),
            out_of_flow: core::mem::take(&mut self.out_of_flow).into_boxed_slice(),
            baselines: Baselines {
                first: self.baselines.first.map(|x| x.1),
                last: self.baselines.last.map(|x| x.1),
            },
            padding: g.padding,
            border: style.border,
            overflow: scroll
                .as_deref()
                .map_or(self.overflow, |sc| sc.border_overflow(size)),
            scroll,
            provisional: ctx.provisional,
            ..Default::default()
        };
        self.refs.root = Some(ctx.arena.insert(frag));
        transition(&mut self.phase, &mut self.index, 10, 0, 0, false);
    }
}

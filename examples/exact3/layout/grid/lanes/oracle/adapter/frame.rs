use gd_native::waterfall::host::Session;

// These fields are provider handles or publication buffers. The running
// depths, collected children and state machine live in the K owner.
pub(crate) struct LanesFrame {
    session: Session,
    kind: QuestionKind,
    children_of: fn(NodeKey) -> BoxChildren,
    walk: Option<BoxChildren>,
    geom: Option<BoxGeometry>,
    repeat: RepeatPlan,
    pending: Option<(u32, NodeKey, Option<ItemGeometry>)>,
    bookmark: bool,
    children: ChildList,
    records: LaneItemList,
    checkpoints: Vec<Rc<LaneCheckpoint>>,
}

fn raw(x: LayoutUnit) -> u64 {
    x.raw() as u64
}
fn unpack(x: u64) -> LayoutUnit {
    LayoutUnit::from_raw(x as i32)
}
fn node_word(n: NodeKey) -> u64 {
    n.index as u64 | ((n.generation as u64) << 32)
}
fn lane_node(n: u64) -> NodeKey {
    NodeKey {
        index: n as u32,
        generation: (n >> 32) as u32,
    }
}

impl Drop for LanesFrame {
    fn drop(&mut self) {
        self.session.destroy(0).unwrap();
    }
}

impl LanesFrame {
    pub(crate) fn new(kind: QuestionKind, children_of: fn(NodeKey) -> BoxChildren) -> Self {
        let mut session = Session::new(1).unwrap();
        session.create(0).unwrap();
        Self {
            session,
            kind,
            children_of,
            walk: None,
            geom: None,
            repeat: RepeatPlan::default(),
            pending: None,
            bookmark: false,
            children: ChildList::default(),
            records: LaneItemList::default(),
            checkpoints: Vec::new(),
        }
    }
    pub(crate) fn can_bookmark(&self) -> bool {
        self.bookmark
    }
    fn send(&mut self, op: u32, v: &[u64], out: &mut [u64]) -> Result<u32, LayoutRefusal> {
        let action = self
            .session
            .drive(0, op, v, out)
            .map_err(|_| LayoutRefusal::Busy)?;
        self.bookmark = action & 256 != 0;
        match action & 255 {
            13 => Err(crate::placement::track_limit()),
            14 => Err(LayoutRefusal::Busy),
            code => Ok(code),
        }
    }
    fn snapshot(&mut self) -> Result<[u64; 196], LayoutRefusal> {
        let mut out = [0; 196];
        self.send(12, &[], &mut out)?;
        Ok(out)
    }
    fn init(&mut self, ctx: &StepContext<'_>, a: usize) -> Result<(), LayoutRefusal> {
        let s = ctx.tree.style(ctx.node);
        let calc = ctx.tree.calc_table();
        let g = BoxGeometry::new(s, &self.kind, calc).map_err(LayoutRefusal::InvalidLength)?;
        let b = 1 - a;
        let gap = |axis: usize| {
            resolve_length(s.gap[axis], g.basis[axis], calc)
                .map(|v| raw(v.unwrap_or_default()))
                .map_err(LayoutRefusal::InvalidLength)
        };
        let gg = gap(a)?;
        let sg = gap(b)?;
        let (tol, inf) = resolve_tolerance(s, ctx.tree.text_style(ctx.node), g.basis[b], calc)
            .map_err(LayoutRefusal::InvalidLength)?;
        let n = [s.grid.columns.len(), s.grid.rows.len()][a];
        let data = [
            a as u64,
            matches!(self.kind, QuestionKind::Intrinsic(_)) as u64,
            gg,
            sg,
            tol as u64,
            inf as u64,
            g.writing.mode as u64,
            g.writing.direction as u64,
            raw(g.edges[0]),
            raw(g.edges[1]),
            raw(g.start[b]),
            g.basis[b].is_some() as u64,
            raw(g.basis[b].unwrap_or_default()),
            raw(g.limits[b][0]),
            raw(g.limits[b][1]),
            raw(g.padding.top),
            raw(g.padding.right),
            raw(g.padding.bottom),
            raw(g.padding.left),
            raw(g.border.left),
            raw(g.border.top),
            g.definite_block as u64,
            s.grid_container.auto_repeat[a].is_some() as u64,
            n as u64,
        ];
        self.geom = Some(g);
        self.walk = Some((self.children_of)(ctx.node));
        self.send(1, &data, &mut [0; 16])?;
        Ok(())
    }
    fn collect(&mut self, ctx: &StepContext<'_>, a: usize) -> Result<(), LayoutRefusal> {
        let walk = self.walk.as_mut().unwrap();
        let mut batch = [0; 257];
        let mut len = 1;
        for _ in 0..32 {
            match walk.step(ctx.tree) {
                Some(Some(node)) => {
                    let cs = ctx.tree.style(node);
                    let [(x, m), (y, n)] = cs.grid_item.placement[a].map(lane_line);
                    batch[len..len + 8].copy_from_slice(&[
                        node_word(node),
                        cs.display as u64,
                        cs.position as u64,
                        cs.order as u64,
                        x as u64,
                        m as u64,
                        y as u64,
                        n as u64,
                    ]);
                    len += 8;
                }
                Some(None) => {}
                None => {
                    batch[0] = 1;
                    break;
                }
            }
        }
        if self.send(3, &batch[..len], &mut [0; 16])? == 9 {
            let s = ctx.tree.style(ctx.node);
            let g = self.geom.as_ref().unwrap();
            if let Some((tracks, gap, inner)) =
                try_resolve_definite_tracks(s, g, a, &self.repeat, ctx.tree.calc_table())
            {
                self.commit(ctx, tracks, gap, inner)?;
            } else {
                self.send(9, &[], &mut [0; 16])?;
            }
        }
        Ok(())
    }
    fn draft(
        &mut self,
        ctx: &StepContext<'_>,
        a: usize,
        count: usize,
        gap: LayoutUnit,
    ) -> Result<(), LayoutRefusal> {
        let s = ctx.tree.style(ctx.node);
        let g = self.geom.as_ref().unwrap();
        let mut tracks = Vec::with_capacity(count);
        let mut input = Vec::with_capacity(4 * count);
        for i in 0..count {
            let (t, _) = lane_track(s, g, a, &self.repeat, ctx.tree.calc_table(), count, i)
                .map_err(|_| LayoutRefusal::InvalidLength(UnitDiagnostic::NanInput))?;
            input.extend([
                lane_breadth(t.max) as u64,
                raw(t.base),
                t.limit.is_some() as u64,
                raw(t.limit.unwrap_or_default()),
            ]);
            tracks.push(t);
        }
        let mut out = vec![0; (count * 3).max(16)];
        self.send(10, &input, &mut out)?;
        for (t, chunk) in tracks.iter_mut().zip(out.chunks_exact(3)) {
            t.base = unpack(chunk[0]);
            t.limit = (chunk[1] != 0).then(|| unpack(chunk[2]));
        }
        let g = self.geom.as_ref().unwrap();
        let [min, max] = g.limits[a];
        let inner = finalize_simple_tracks(&mut tracks, gap, g.basis[a], min, max, g.align[a]);
        self.commit(ctx, tracks, gap, inner)
    }
    fn commit(
        &mut self,
        ctx: &StepContext<'_>,
        tracks: Vec<Track>,
        gap: LayoutUnit,
        inner: LayoutUnit,
    ) -> Result<(), LayoutRefusal> {
        let s = ctx.tree.style(ctx.node);
        let g = self.geom.as_ref().unwrap();
        let mut input = vec![
            raw(inner),
            raw(gap),
            ctx.provisional.is_some() as u64,
            (g.writing == Writing::default()) as u64,
            g.basis[0].is_some() as u64,
            s.is_scroll_container() as u64,
            s.aspect_ratio.is_some() as u64,
            g.basis[1].is_some() as u64,
        ];
        for t in tracks {
            input.extend([t.start as u64, raw(t.base)]);
        }
        self.send(11, &input, &mut [0; 16])?;
        Ok(())
    }
    fn ask(
        &mut self,
        ctx: &StepContext<'_>,
        a: usize,
        op: u32,
        v: &[u64],
    ) -> Result<FrameStep, LayoutRefusal> {
        let node = lane_node(v[0]);
        let cs = ctx.tree.style(node);
        if op == 5 && v[4] != 0 {
            let snap = self.snapshot()?;
            self.checkpoints.push(Rc::new(LaneCheckpoint {
                item_idx: v[5] as usize,
                cursor: snap[0] as u32,
                running_pos: (0..snap[2] as usize)
                    .map(|i| snap[4 + 3 * i] as i64)
                    .collect(),
                has_item: snap[1],
            }));
        }
        let g = self.geom.as_ref().unwrap();
        let mut held = None;
        let kind = match op {
            4 => QuestionKind::Intrinsic(IntrinsicInput {
                writing: g.writing,
                env: g.env,
                percent_basis: g.basis,
                definite_block: g.basis[1].filter(|_| g.definite_block),
                ignore_inline_bounds: false,
                ..Default::default()
            }),
            5 => {
                let it = lanes_item_geometry(
                    g,
                    ctx.tree.style(ctx.node),
                    cs,
                    ctx.tree.has_measured_leaf(node),
                    a,
                    v[1] as i64,
                    unpack(v[2]),
                    v[3] as i64,
                    ctx.tree.calc_table(),
                )
                .map_err(LayoutRefusal::InvalidLength)?;
                let space = it.space.clone();
                held = Some(it);
                QuestionKind::Layout(space)
            }
            6 => QuestionKind::Layout(ConstraintSpace {
                available: [
                    Available::Definite(unpack(v[1])),
                    Available::Definite(unpack(v[2])),
                ],
                percent_basis: [Some(unpack(v[1])), Some(unpack(v[2]))],
                new_formatting_context: true,
                writing: cs.writing,
                env: g.env,
                ..Default::default()
            }),
            _ => unreachable!(),
        };
        self.pending = Some((op, node, held));
        Ok(FrameStep::Ask(Question {
            solver: child_solver(cs.display),
            node,
            kind,
        }))
    }
    fn accept(
        &mut self,
        ctx: &mut StepContext<'_>,
        a: usize,
        answer: FrameAnswer,
    ) -> Result<(), LayoutRefusal> {
        let proof = ctx.child_proof.take();
        let Some((op, node, held)) = self.pending.take() else {
            return Ok(());
        };
        let cs = ctx.tree.style(node);
        let calc = ctx.tree.calc_table();
        let g = self.geom.as_ref().unwrap();
        let mut out = [0; 16];
        match (op, answer) {
            (4, FrameAnswer::Intrinsic(sizes)) => {
                let m = resolve_lengths(cs.margin, [g.basis[0]; 4], calc)
                    .map_err(LayoutRefusal::InvalidLength)?
                    .map(|x| raw(x.unwrap_or_default()));
                self.send(
                    op,
                    &[
                        raw(sizes.min_content),
                        raw(sizes.max_content),
                        m[0],
                        m[1],
                        m[2],
                        m[3],
                    ],
                    &mut out,
                )?;
            }
            (5 | 6, FrameAnswer::Layout(fid)) => {
                let (size, r, lines, fragment_proof, empty) = ctx.arena.with(fid, |f| {
                    (
                        f.size,
                        f.overflow_for_parent(cs),
                        f.baselines,
                        f.proof,
                        f.out_of_flow.is_empty(),
                    )
                });
                if let Some(it) = held {
                    let logical = logical_size(g.writing, size);
                    let grid_off = it.offset(a, logical[a]);
                    let relative =
                        cs.position == Position::Relative && cs.inset != [LengthValue::Auto; 4];
                    let delta = if relative {
                        relative_offset(
                            cs.inset,
                            [Some(it.size[0]), (a == 1).then_some(it.size[1])],
                            g.writing,
                            calc,
                        )
                        .map_err(LayoutRefusal::InvalidLength)?
                    } else {
                        LayoutPoint::default()
                    };
                    let data = [
                        raw(r.x),
                        raw(r.y),
                        raw(r.width),
                        raw(r.height),
                        raw(size.width),
                        raw(size.height),
                        raw(it.margin[1 - a][0].unwrap_or_default()),
                        raw(it.margin[1 - a][1].unwrap_or_default()),
                        grid_off as u64,
                        raw(delta.x),
                        raw(delta.y),
                        relative as u64,
                        lines.first.is_some() as u64,
                        raw(lines.first.unwrap_or_default()),
                        lines.last.is_some() as u64,
                        raw(lines.last.unwrap_or_default()),
                        proof.map_or(u64::MAX, |x| x as u64),
                        fragment_proof as u64,
                        empty as u64,
                    ];
                    self.send(op, &data, &mut out)?;
                    if self.bookmark {
                        self.records.push(LaneItemRecord {
                            start_lane: out[2] as u16,
                            span: out[3] as u16,
                            stack_start: out[4] as i32,
                            outer_stack: out[5] as i32,
                        });
                    }
                } else {
                    let left = resolve_length(cs.inset[3], g.basis[0], calc)
                        .map_err(LayoutRefusal::InvalidLength)?
                        .unwrap_or_default();
                    let top = resolve_length(cs.inset[0], g.basis[1], calc)
                        .map_err(LayoutRefusal::InvalidLength)?
                        .unwrap_or_default();
                    self.send(
                        op,
                        &[
                            raw(r.x),
                            raw(r.y),
                            raw(r.width),
                            raw(r.height),
                            raw(left),
                            raw(top),
                        ],
                        &mut out,
                    )?;
                }
                self.children.push(
                    ctx.arena,
                    PlacedChild {
                        fragment: fid,
                        offset: LayoutPoint {
                            x: unpack(out[0]),
                            y: unpack(out[1]),
                        },
                    },
                );
            }
            _ => {
                self.send(16, &[], &mut out)?;
            }
        }
        Ok(())
    }
    fn publish(
        &mut self,
        ctx: &StepContext<'_>,
        a: usize,
        v: &[u64],
    ) -> Result<FrameStep, LayoutRefusal> {
        let snapshot = if self.bookmark && ctx.provisional.is_none() {
            Some(self.snapshot()?)
        } else {
            None
        };
        let g = self.geom.as_ref().unwrap();
        let s = ctx.tree.style(ctx.node);
        let key = ctx.key.unwrap_or_default();
        let fid = ctx.arena.insert(Fragment {
            node: ctx.node,
            key,
            size: LayoutSize {
                width: unpack(v[0]),
                height: unpack(v[1]),
            },
            overflow: LayoutRect {
                x: unpack(v[2]),
                y: unpack(v[3]),
                width: unpack(v[4]),
                height: unpack(v[5]),
            },
            proof: [
                HeightProof::Definite,
                HeightProof::Measured,
                HeightProof::Unproved,
            ][v[6] as usize],
            baselines: Baselines {
                first: (v[7] != 0).then(|| unpack(v[8])),
                last: (v[7] != 0).then(|| unpack(v[9])),
            },
            padding: g.padding,
            border: s.border,
            children: core::mem::take(&mut self.children),
            provisional: ctx.provisional,
            ..Default::default()
        });
        if let Some(p) = snapshot {
            let lanes = 0..p[2] as usize;
            let rec = LanesRecord {
                fragment: fid,
                space: key.0,
                run_serial: 0,
                grid_axis: a as u8,
                track_starts: lanes.clone().map(|i| p[5 + 3 * i] as i64).collect(),
                track_sizes: lanes.clone().map(|i| unpack(p[6 + 3 * i])).collect(),
                equal_tracks: v[10] != 0,
                overflow_contained: v[11] != 0,
                grid_gap: unpack(v[12]),
                stack_gap: unpack(v[13]),
                tolerance: v[14] as i64,
                tolerance_infinite: v[15] != 0,
                content_start: LayoutPoint {
                    x: g.start[0],
                    y: g.start[1],
                },
                padding: g.padding,
                border: s.border,
                justify_items: s.grid_container.justify_items,
                align_items: s.align_items,
                checkpoints: core::mem::take(&mut self.checkpoints),
                tail_cursor: p[0] as u32,
                tail_has_item: p[1],
                tail_running_pos: lanes.map(|i| p[4 + 3 * i] as i64).collect(),
                items: core::mem::take(&mut self.records),
            };
            ctx.arena.set_lanes_record(ctx.node, Some(Rc::new(rec)));
        }
        Ok(FrameStep::Finish(FrameAnswer::Layout(fid)))
    }
    pub(crate) fn step(&mut self, ctx: &mut StepContext<'_>, budget: &mut Budget) -> FrameStep {
        self.run(ctx, budget).unwrap_or_else(FrameStep::Refuse)
    }
    fn run(
        &mut self,
        ctx: &mut StepContext<'_>,
        budget: &mut Budget,
    ) -> Result<FrameStep, LayoutRefusal> {
        let s = ctx.tree.style(ctx.node);
        let a = grid_axis_for(s);
        if let Some(reply) = ctx.child.take() {
            self.accept(ctx, a, reply?)?;
        }
        while budget.charge(1) {
            let mut out = [0; 16];
            match self.send(0, &[], &mut out)? {
                0 => {}
                1 => self.init(ctx, a)?,
                2 => {
                    let ready = self.repeat.step(
                        s,
                        a,
                        self.geom.as_ref().unwrap(),
                        ctx.tree.calc_table(),
                    )?;
                    let count = if ready {
                        self.repeat
                            .count([s.grid.columns.len(), s.grid.rows.len()][a])
                            as u64
                    } else {
                        u64::MAX
                    };
                    self.send(2, &[count], &mut out)?;
                }
                3 => self.collect(ctx, a)?,
                op @ 4..=6 => return self.ask(ctx, a, op, &out),
                7 => {
                    return Ok(FrameStep::Finish(FrameAnswer::Intrinsic(MinMaxSizes {
                        min_content: unpack(out[0]),
                        max_content: unpack(out[1]),
                    })))
                }
                8 => return self.publish(ctx, a, &out),
                10 => self.draft(ctx, a, out[0] as usize, unpack(out[1]))?,
                _ => unreachable!(),
            }
        }
        Ok(FrameStep::Continue)
    }
}

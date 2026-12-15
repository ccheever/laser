use super::*;

// Counts occupy signed row words. Identifiers and the track advance
// use all 32 bits and are decoded by as_u32 in K.
pub(super) fn count(n: usize) -> Result<u32, LayoutRefusal> {
    let n = i32::try_from(n).map_err(|_| LayoutRefusal::UnsupportedSpace)?;
    Ok(n.cast_unsigned())
}
fn extent(base: u32, n: usize) -> Result<u32, LayoutRefusal> {
    base.checked_add(count(n)?)
        .filter(|&v| v <= i32::MAX.cast_unsigned())
        .ok_or(LayoutRefusal::UnsupportedSpace)
}
fn accepted(ok: bool) -> Result<(), LayoutRefusal> {
    ok.then_some(()).ok_or(LayoutRefusal::UnsupportedSpace)
}

fn display(s: &BoxStyle) -> i32 {
    match s.display {
        Display::Block => 1,
        Display::Flex => 2,
        Display::Grid => 3,
        Display::None => 4,
        _ => 0,
    }
}
fn length(v: LengthValue) -> i32 {
    match v {
        LengthValue::Auto => 0,
        LengthValue::Px(_) => 1,
        _ if v.is_percentage() => 2,
        _ => 3,
    }
}
fn insets(s: &BoxStyle) -> i32 {
    s.inset.iter().enumerate().fold(0, |bits, (i, &v)| {
        bits | match length(v) {
            0 => 1 << i,
            1 => 16 << i,
            _ => 0,
        }
    })
}
fn position(s: &BoxStyle) -> i32 {
    match s.position {
        Position::Relative => 1,
        Position::Absolute => 2,
        Position::Fixed => 3,
        _ => 0,
    }
}
impl Bridge {
    pub(super) fn admit(&mut self, c: &StepContext<'_>) -> Result<(), LayoutRefusal> {
        let t = c.tree;
        if t.style(c.node).leaf_sizing == LeafSizing::Button {
            block::check_button_contents(t, c.node)?
        }
        let mut nodes = vec![t.parent(c.node), Some(c.node)];
        let mut i = 0;
        while i < nodes.len() {
            let mut row = [0; 22];
            row[0] = -1;
            if let Some(node) = nodes[i] {
                let s = t.style(node);
                let col = s.column_style();
                let first = nodes.len();
                if i != 0 {
                    extent(count(first)?, t.children(node).len())?;
                    nodes.extend(t.children(node).iter().copied().map(Some))
                }
                row = [
                    node.index as i32,
                    node.generation as i32,
                    count(first)?.cast_signed(),
                    count(nodes.len() - first)?.cast_signed(),
                    display(s),
                    position(s),
                    (s.leaf_sizing == LeafSizing::Button) as i32,
                    length(s.size[0]),
                    length(s.size[1]),
                    s.size[1].is_percentage_in(t.calc_table()) as i32,
                    (s.float != FloatSide::None) as i32,
                    t.text(node).is_empty() as i32,
                    (col.breaks == [ColumnBreak::Auto; 2]) as i32,
                    t.paragraph_limit(node).is_some() as i32,
                    s.establishes_columns() as i32,
                    insets(s),
                    s.is_scroll_container() as i32,
                    (col.fill == ColumnFill::Auto) as i32,
                    s.flex_direction as i32,
                    s.align_content as i32,
                    s.align_self as i32,
                    s.align_items as i32,
                ];
            }
            accepted(self.session.style(0, &row).unwrap())?;
            i += 1;
        }
        let tag = self
            .session
            .admit(0, self.space.fragmentainer.is_some())
            .unwrap();
        if tag != 0 {
            return Err(reason(tag));
        }
        Ok(())
    }
    pub(super) fn initialize(
        &mut self,
        c: &StepContext<'_>,
        tracks: [u64; 3],
    ) -> Result<(), LayoutRefusal> {
        let m = &self.metrics;
        let s = c.tree.style(c.node);
        let d = [
            i32::try_from(tracks[0]).map_err(|_| LayoutRefusal::UnsupportedSpace)?,
            i32::try_from(tracks[1]).map_err(|_| LayoutRefusal::UnsupportedSpace)?,
            u32::try_from(tracks[2])
                .map_err(|_| LayoutRefusal::UnsupportedSpace)?
                .cast_signed(),
            m.inner(0).unwrap().raw(),
            m.start.x.raw(),
            m.start.y.raw(),
            m.inner(1).unwrap_or_default().raw(),
            m.edges[1].raw(),
            m.min[1].raw(),
            m.clamp(1, U::MAX).raw(),
            m.size[1].unwrap_or_default().raw(),
            m.size[1].is_some() as i32,
            m.grows[1] as i32,
            m.definite[1] as i32,
            (s.writing.direction == Direction::Rtl) as i32,
            0,
            self.space.layout_root as i32,
            (s.position != Position::Static) as i32,
            0,
        ];
        accepted(self.session.init(0, &d).unwrap())
    }
    fn send(&mut self, d: &[i32]) -> Result<u32, LayoutRefusal> {
        let id = self.boxes;
        let end = extent(id, 1)?;
        accepted(self.session.fragment(0, d).unwrap())?;
        self.boxes = end;
        Ok(id)
    }
    fn row(
        &mut self,
        c: &StepContext<'_>,
        p: PlacedChild,
        parent: u32,
        first: u32,
        basis: U,
        collapsed: U,
        old: bool,
    ) -> Result<u32, LayoutRefusal> {
        let f = c.arena.get(p.fragment);
        let mut d = [0; 80];
        let r = f.overflow;
        d[..15].copy_from_slice(&[
            f.node.index as i32,
            f.node.generation as i32,
            p.fragment.0 as i32,
            parent as i32,
            first as i32,
            count(f.children.len())?.cast_signed(),
            p.offset.x.raw(),
            p.offset.y.raw(),
            f.size.width.raw(),
            f.size.height.raw(),
            f.index as i32,
            r.x.raw(),
            r.y.raw(),
            r.width.raw(),
            r.height.raw(),
        ]);
        if old && !c.tree.contains(f.node.owner()) {
            return self.send(&d);
        }
        let s = c.tree.style(f.node);
        let axis = usize::from(s.writing.mode != WritingMode::HorizontalTb);
        d[15..29].copy_from_slice(&[
            (s.overflow[axis] != Overflow::Visible) as i32,
            (s.overflow[axis ^ 1] != Overflow::Visible) as i32,
            f.padding.top.raw(),
            f.padding.bottom.raw(),
            f.border.top.raw(),
            f.border.bottom.raw(),
            (f.border != LayoutSides::default() || f.padding != LayoutSides::default()) as i32,
            f.baselines.first.is_some() as i32,
            f.baselines.first.unwrap_or_default().raw(),
            f.baselines.last.is_some() as i32,
            f.baselines.last.unwrap_or_default().raw(),
            f.lines.is_some() as i32,
            self.lines as i32,
            0,
        ]);
        if let Some(lines) = f.lines {
            for line in c.arena.lines(lines).iter() {
                let b = line.bounds();
                accepted(
                    self.session
                        .line(
                            0,
                            &[
                                line.origin.y.raw(),
                                line.height.raw(),
                                line.baseline.raw(),
                                b.x.raw(),
                                b.y.raw(),
                                b.width.raw(),
                                b.height.raw(),
                            ],
                        )
                        .unwrap(),
                )?;
                self.lines = extent(self.lines, 1)?;
                d[28] += 1;
            }
        }
        d[42] = (!f.out_of_flow.is_empty()) as i32;
        let m = block::sides(s.margin, Some(basis), c.tree.calc_table());
        let next = resolve_length(s.margin[0], Some(collapsed), c.tree.calc_table());
        let offer = c.arena.space(f.key.0);
        d[59] = m.unwrap_or_default().top.raw();
        d[60] = m.is_ok() as i32;
        d[61] = next.unwrap_or_default().unwrap_or_default().raw();
        d[62] = next.is_ok() as i32;
        d[63] = offer.percent_basis[1].is_some() as i32;
        d[69] = f.scroll.as_ref().map_or(0, |s| s.overflow.y.raw());
        d[70] = f.scroll.as_ref().map_or(-1, |s| s.overflow.height.raw());
        d[77] = resolve_length(s.margin[0], offer.percent_basis[0], c.tree.calc_table())
            .ok()
            .flatten()
            .is_some_and(|v| v > ZERO) as i32;
        self.style(c, f.node, &mut d)?;
        self.send(&d)
    }
    fn style(
        &self,
        c: &StepContext<'_>,
        node: NodeKey,
        d: &mut [i32],
    ) -> Result<(), LayoutRefusal> {
        let t = c.tree;
        let s = t.style(node);
        let text = t.text_style(node);
        let col = s.column_style();
        let parent = t.parent(node);
        let key = parent.unwrap_or(NodeKey {
            index: u32::MAX,
            generation: 0,
        });
        let p = parent.map(|n| t.style(n));
        let inset = s.inset.iter().enumerate().fold(0, |bits, (i, &v)| {
            bits | match length(v) {
                0 => 1 << i,
                1 => 16 << i,
                _ => 0,
            }
        });
        d[0] = node.index as i32;
        d[1] = node.generation as i32;
        d[29..42].copy_from_slice(&[
            text.orphans.0.get().into(),
            text.widows.0.get().into(),
            (text.white_space == WhiteSpace::Normal) as i32,
            display(s),
            match s.position {
                Position::Relative => 1,
                Position::Absolute => 2,
                Position::Fixed => 3,
                _ => 0,
            },
            (s.float != FloatSide::None) as i32,
            s.is_scroll_container() as i32,
            s.establishes_columns() as i32,
            (s.leaf_sizing == LeafSizing::Button) as i32,
            s.leaf_sizing.is_replaced() as i32,
            t.has_measured_leaf(node) as i32,
            (!t.text(node).is_empty()) as i32,
            count(t.children(node).len())?.cast_signed(),
        ]);
        d[43..59].copy_from_slice(&[
            col.breaks[0] as i32,
            col.breaks[1] as i32,
            col.avoid_inside as i32,
            col.clone_decorations as i32,
            col.spans_all as i32,
            block::is_inline(s) as i32,
            (s.align_content != AlignContent::Normal) as i32,
            s.flex_direction as i32,
            (s.flex_wrap != FlexWrap::Nowrap) as i32,
            (col.fill == ColumnFill::Auto) as i32,
            col.count.is_some_and(|n| n.get() == 1) as i32,
            length(s.size[0]),
            length(s.size[1]),
            inset,
            s.size[1].is_percentage_in(t.calc_table()) as i32,
            s.margin.iter().any(|v| v.is_percentage()) as i32,
        ]);
        d[64..69].copy_from_slice(&[
            s.margin[0].is_zero_px() as i32,
            (s.margin[0] == LengthValue::Auto) as i32,
            s.margin[0].is_percentage() as i32,
            s.padding[0].is_zero_px() as i32,
            match s.size[1] {
                LengthValue::Px(v) => v.to_bits() as i32,
                _ => 0,
            },
        ]);
        d[71] = key.index as i32;
        d[72] = key.generation as i32;
        d[73] = t
            .children(node)
            .iter()
            .any(|&n| block::positioned(t.style(n))) as i32;
        d[76] = p.is_some_and(|s| matches!(s.display, Display::Flex | Display::Grid)) as i32;
        d[79] = p.is_some_and(|s| s.display == Display::Flex) as i32;
        Ok(())
    }
    pub(super) fn project(
        &mut self,
        c: &StepContext<'_>,
        id: FragmentId,
    ) -> Result<u32, LayoutRefusal> {
        let base = self.boxes;
        let mut q = vec![(
            PlacedChild {
                fragment: id,
                offset: LayoutPoint::default(),
            },
            u32::MAX,
            ZERO,
            ZERO,
        )];
        let mut i = 0;
        while i < q.len() {
            let (p, parent, w, w2) = q[i];
            let f = c.arena.get(p.fragment);
            let index = self.row(c, p, parent, extent(base, q.len())?, w, w2, false)?;
            extent(extent(base, q.len())?, f.children.len())?;
            let width = f.size.width - f.padding.left - f.padding.right;
            q.extend(
                f.children
                    .iter()
                    .map(|&c| (c, index, width, width - f.border.left - f.border.right)),
            );
            i += 1;
        }
        Ok(base)
    }
    pub(super) fn snapshot(&mut self, c: &StepContext<'_>) -> Result<(), LayoutRefusal> {
        self.project(c, self.content)?;
        count(c.arena.get(self.content).out_of_flow.len())?;
        let t = c.tree;
        for (i, e) in c.arena.get(self.content).out_of_flow.iter().enumerate() {
            let node = e.node;
            let p = t.parent(node);
            let mut d = [0; 80];
            self.style(c, node, &mut d)?;
            let source = self.send(&d)?;
            accepted(
                self.session
                    .flow(
                        0,
                        &[
                            source as i32,
                            count(i)?.cast_signed(),
                            e.static_position.x.raw(),
                            e.static_position.y.raw(),
                            e.containing_block.is_some() as i32,
                            (t.children(node).is_empty() && t.text(node).is_empty()) as i32,
                            p.is_some_and(|p| t.style(p).display == Display::Block) as i32,
                            p.is_some_and(|p| t.style(p).establishes_columns()) as i32,
                            0,
                            (p == Some(c.node)) as i32,
                        ],
                    )
                    .unwrap(),
            )?;
        }
        for child in c.arena.get(self.content).children.iter() {
            let f = c.arena.get(child.fragment);
            for e in f.out_of_flow.iter() {
                self.session
                    .anchor(
                        0,
                        &[
                            f.node.index as i32,
                            f.node.generation as i32,
                            e.node.index as i32,
                            e.node.generation as i32,
                            e.static_position.x.raw(),
                            e.static_position.y.raw(),
                            e.containing_block.is_some() as i32,
                        ],
                    )
                    .unwrap();
            }
        }
        if let Some(record) = c.arena.column_record(c.node) {
            // Validate the graph loan before dereferencing any retained id.
            if record.node != c.node || !c.arena.contains(record.content) {
                return Ok(());
            }
            let old = self.boxes;
            self.row(
                c,
                PlacedChild {
                    fragment: record.content,
                    offset: LayoutPoint::default(),
                },
                u32::MAX,
                extent(old, 1)?,
                ZERO,
                ZERO,
                true,
            )?;
            for &p in c.arena.get(record.content).children.iter() {
                self.row(c, p, old, 0, ZERO, ZERO, true)?;
            }
            self.session
                .prior(
                    0,
                    old,
                    record.column_width.raw() as u32,
                    record.block_size.raw() as u32,
                )
                .unwrap();
            count(record.columns.len())?;
            for col in &record.columns {
                count(col.next.as_deref().unwrap_or_default().len())?;
                let base = self.boxes;
                // Keep the roots contiguous for reuse, followed by their
                // children. K compares those ids before replacing a parent.
                let mut first = extent(base, col.pieces.len())?;
                for &p in &col.pieces {
                    let n = c.arena.get(p.fragment).children.len();
                    self.row(c, p, old, if n == 0 { 0 } else { first }, ZERO, ZERO, true)?;
                    first = extent(first, n)?;
                }
                for (i, p) in col.pieces.iter().enumerate() {
                    for &child in c.arena.get(p.fragment).children.iter() {
                        self.row(c, child, extent(base, i)?, 0, ZERO, ZERO, true)?;
                    }
                }
                accepted(
                    self.session
                        .recorded(
                            0,
                            col.start.raw() as u32,
                            col.reach.raw() as u32,
                            base,
                            count(col.pieces.len())?,
                            col.next.is_some(),
                            col.next.as_deref().unwrap_or_default(),
                        )
                        .unwrap(),
                )?;
            }
        }
        Ok(())
    }
}

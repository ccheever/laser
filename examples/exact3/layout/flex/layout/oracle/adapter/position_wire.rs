fn position_sides(s: LayoutSides) -> [u32; 4] {
    [s.top, s.right, s.bottom, s.left].map(|x| x.raw() as u32)
}
fn position_box(r: LayoutRect) -> [u32; 4] {
    [r.x, r.y, r.width, r.height].map(|x| x.raw() as u32)
}
impl Layout {
    fn position_input(&self) -> [u32; 98] {
        let mut d = [0; 98];
        d[..50].copy_from_slice(&self.line_input(None, None, &[])[..50]);
        d
    }
    fn static_input(&self, node: NodeKey, ctx: &StepContext<'_>, p: &BoxStyle) -> [u32; 98] {
        let mut d = self.position_input();
        d[50..53].copy_from_slice(&[
            p.justify_content as u32,
            p.align_items as u32,
            ctx.tree.style(node).align_self as u32,
        ]);
        d
    }
    fn forward_input(&self, ctx: &StepContext<'_>) -> ([u32; 98], Option<OutOfFlow>) {
        let last = self.placed.get(self.placed.len() - 1).unwrap();
        let mut d = [0; 98];
        let entry = ctx.arena.with(last.fragment, |f| {
            let s = ctx.tree.style(f.node);
            d[..9].copy_from_slice(&[
                self.descendants as u32,
                f.out_of_flow.len() as u32,
                last.offset.x.raw() as u32,
                last.offset.y.raw() as u32,
                f.size.width.raw() as u32,
                f.size.height.raw() as u32,
                s.writing.mode as u32,
                s.writing.direction as u32,
                s.position as u32,
            ]);
            d[9..13].copy_from_slice(&position_sides(s.border));
            d[13..17].copy_from_slice(&position_sides(s.scrollbar_gutter));
            d[17..19].copy_from_slice(&s.overflow.map(|x| x as u32));
            f.out_of_flow.get(self.descendants).copied()
        });
        if let Some(e) = entry {
            d[19..23].copy_from_slice(&[
                ctx.tree.style(e.node).position as u32,
                e.static_position.x.raw() as u32,
                e.static_position.y.raw() as u32,
                e.containing_block.is_some() as u32,
            ]);
            if let Some(cb) = e.containing_block {
                d[23..27].copy_from_slice(&position_box(cb.padding_box));
                d[27] = cb.writing.mode as u32;
                d[28] = cb.writing.direction as u32;
            }
        }
        (d, entry)
    }
    fn queue_input(&self) -> [u32; 98] {
        let mut d = [0; 98];
        if let Some(e) = self.extras.as_ref() {
            d[0] = e.position.is_some() as u32;
            d[1] = e.pending_oof.len() as u32;
        }
        d
    }
    fn fixed_position(&self) -> [u32; 3] {
        let f = self.space.fixed;
        [
            raw(f[0].map(|x| x.0)),
            raw(f[1].map(|x| x.0)),
            bits(f.map(|x| x.is_some())),
        ]
    }
    fn container_input(&self, p: &BoxStyle, entry: OutOfFlow, s: &BoxStyle) -> [u32; 98] {
        let mut d = self.position_input();
        d[50..54].copy_from_slice(&[
            self.space.layout_root as u32,
            entry.containing_block.is_some() as u32,
            p.position as u32,
            s.position as u32,
        ]);
        d[54..58].copy_from_slice(&position_sides(p.absolute_clearance));
        d[58..61].copy_from_slice(&self.fixed_position());
        d
    }
    fn position_fragment(
        &self,
        ctx: &StepContext<'_>,
        p: &BoxStyle,
        id: FragmentId,
        offset: LayoutPoint,
    ) -> [u32; 98] {
        let mut d = self.position_input();
        d[50..74].copy_from_slice(&container_words(p, &self.space, ctx.tree.calc_table())[..24]);
        for (j, v) in self.bounds.fx_bounds().into_iter().enumerate() {
            write_long(&mut d, 74 + j * 2, v);
        }
        ctx.arena.with(id, |f| {
            let s = ctx.tree.style(f.node);
            d[82] = f.size.width.raw() as u32;
            d[83] = f.size.height.raw() as u32;
            d[84..88].copy_from_slice(&position_box(f.overflow));
            d[88..94].copy_from_slice(&[
                s.writing.mode as u32,
                s.overflow[0] as u32,
                s.overflow[1] as u32,
                offset.x.raw() as u32,
                offset.y.raw() as u32,
                (!f.out_of_flow.is_empty()) as u32,
            ]);
        });
        d[94..97].copy_from_slice(&self.fixed_position());
        d[97] = self.descendants as u32;
        d
    }
}

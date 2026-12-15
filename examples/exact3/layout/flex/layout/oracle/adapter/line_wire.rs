fn write_long(d: &mut [u32], i: usize, v: i64) {
    d[i] = v as u32;
    d[i + 1] = (v >> 32) as u32;
}
impl Line {
    fn project_line(&self, d: &mut [u32]) {
        d[0] = self.start as u32;
        d[1] = self.end as u32;
        write_long(d, 2, self.hypothetical.raw());
        write_long(d, 4, self.extras);
        write_long(d, 6, self.bases.growing_total);
        write_long(d, 8, self.bases.grows.to_bits() as i64);
        if let Some(k) = self.bases.shrink {
            d[10] = k.index;
            d[11] = k.generation;
            d[12] = 1;
        }
        d[13..19].copy_from_slice(&[
            self.cross.raw() as u32,
            raw(self.ascent),
            self.descent.raw() as u32,
            raw(self.last_ascent),
            self.last_descent.raw() as u32,
            bits([self.ascent.is_some(), self.last_ascent.is_some()]),
        ]);
        write_long(d, 19, self.main_used);
        d[21] = self.auto_margins as u32;
        d[22] = self.has_baseline as u32;
    }
}
impl Layout {
    fn line_input(&self, line: Option<&Line>, item: Option<&Item>, x: &[u32]) -> [u32; 156] {
        let mut d = [0; 156];
        d[..33].copy_from_slice(&state_words(&self.c));
        d[33] = self.c.writing.mode as u32;
        d[34] = self.c.writing.direction as u32;
        d.copy_within(21..31, 35);
        d[45..52].copy_from_slice(&[
            self.main.raw() as u32,
            self.cross.raw() as u32,
            self.line as u32,
            self.i as u32,
            self.lines.len() as u32,
            self.natural_main.raw() as u32,
            self.targets.len() as u32,
        ]);
        write_long(&mut d, 52, self.cross_sum);
        write_long(&mut d, 54, self.main_cursor);
        write_long(&mut d, 56, self.cross_cursor);
        write_long(&mut d, 58, self.line_offset);
        d[60] = self.auto_index as u32;
        d[61] = self.proved as u32;
        d[62] = self.independent as u32;
        if let Some(l) = line {
            l.project_line(&mut d[64..]);
        }
        if let Some(it) = item {
            d[90..145].copy_from_slice(&item_words(it));
            d[145] = it.node.index;
            d[146] = it.node.generation;
        }
        d[147..147 + x.len()].copy_from_slice(x);
        d
    }
    fn add_input(&self, parent: &BoxStyle, s: &BoxStyle) -> [u32; 156] {
        let [tag, offer] = availability(self.space.available[self.c.main]);
        self.line_input(
            self.lines.last(),
            self.items.last(),
            &[
                parent.flex_wrap as u32,
                tag,
                offer,
                s.flex_grow.to_bits(),
                s.flex_shrink.to_bits(),
            ],
        )
    }
    fn cross_input(&self, ctx: &StepContext<'_>, id: FragmentId, keep_new: bool) -> [u32; 156] {
        let it = &self.items[self.i];
        let (proof, size, b) = ctx.arena.with(id, |f| (f.proof, f.size, f.baselines));
        self.line_input(
            Some(&self.lines[self.line]),
            Some(it),
            &[
                proof as u32,
                size.width.raw() as u32,
                size.height.raw() as u32,
                ctx.tree.style(it.node).writing.mode as u32,
                raw(b.first),
                raw(b.last),
                bits([b.first.is_some(), b.last.is_some()]),
                self.targets[self.i].size.raw() as u32,
                keep_new as u32,
            ],
        )
    }
    fn pack_input(&self, s: &BoxStyle) -> [u32; 156] {
        self.line_input(
            Some(&self.lines[self.line]),
            None,
            &[s.align_content as u32, s.flex_wrap as u32],
        )
    }
}

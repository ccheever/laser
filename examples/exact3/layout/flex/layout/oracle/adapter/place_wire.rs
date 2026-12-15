impl Layout {
    fn place_input(
        &self,
        ctx: &StepContext<'_>,
        parent: &BoxStyle,
        id: FragmentId,
        owned: bool,
    ) -> Vec<u32> {
        let it = &self.items[self.i];
        let mut d = self
            .line_input(Some(&self.lines[self.line]), Some(it), &[])
            .to_vec();
        d.push(owned as u32);
        ctx.arena.with(id, |f| {
            let r = f.overflow;
            let b = f.baselines;
            d.extend([
                f.size.width.raw() as u32,
                f.size.height.raw() as u32,
                f.proof as u32,
                raw(b.first),
                raw(b.last),
                bits([b.first.is_some(), b.last.is_some()]),
                r.x.raw() as u32,
                r.y.raw() as u32,
                r.width.raw() as u32,
                r.height.raw() as u32,
                (!f.out_of_flow.is_empty()) as u32,
                f.provisional.is_some() as u32,
            ]);
        });
        let s = ctx.tree.style(it.node);
        let b = self.baselines;
        let fixed = self.space.fixed;
        d.extend([
            s.overflow[0] as u32,
            s.overflow[1] as u32,
            s.writing.mode as u32,
            parent.justify_content as u32,
            raw(b.first),
            raw(b.last),
            bits([b.first.is_some(), b.last.is_some()]),
            self.first_aligned as u32,
            self.last_aligned as u32,
            self.descendants as u32,
            raw(fixed[0].map(|x| x.0)),
            raw(fixed[1].map(|x| x.0)),
            bits(fixed.map(|x| x.is_some())),
        ]);
        let calc = ctx.tree.calc_table();
        d.extend(container_words(parent, &self.space, calc));
        for v in s.inset {
            d.extend(len_words(v));
        }
        for x in self.bounds.fx_bounds() {
            d.extend([x as u32, (x >> 32) as u32]);
        }
        debug_assert_eq!(d.len(), 306);
        d.extend(calc_words(calc));
        d
    }
}

impl Layout {
    fn finish_input(&self, ctx: &StepContext<'_>, parent: &BoxStyle) -> Vec<u32> {
        let mut d = self.line_input(None, None, &[]).to_vec();
        let fixed = self.space.fixed;
        d.extend([
            raw(fixed[0].map(|x| x.0)),
            raw(fixed[1].map(|x| x.0)),
            bits(fixed.map(|x| x.is_some())),
        ]);
        for x in self.bounds.fx_bounds() {
            d.extend([x as u32, (x >> 32) as u32]);
        }
        d.extend(container_words(parent, &self.space, ctx.tree.calc_table()));
        let b = self.baselines;
        d.extend([
            raw(b.first),
            raw(b.last),
            bits([b.first.is_some(), b.last.is_some()]),
            self.placed.len() as u32,
            self.extras.as_ref().map_or(0, |e| e.oof.len()) as u32,
        ]);
        d
    }
}

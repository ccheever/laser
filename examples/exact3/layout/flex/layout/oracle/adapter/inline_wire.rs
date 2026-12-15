impl Layout {
    fn inline_input(&self, parent: &BoxStyle, ctx: &StepContext<'_>, x: u32, y: u32) -> Vec<u32> {
        let calc = ctx.tree.calc_table();
        let mut d = container_words(parent, &self.space, calc).to_vec();
        d.extend(state_words(&self.c));
        d.extend(availability(self.space.available[0]));
        d.extend([x, y]);
        d.extend(calc_words(calc));
        d
    }
}

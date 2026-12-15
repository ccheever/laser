fn cold_input(values: &[u32]) -> [u32; 64] {
    let mut d = [0; 64];
    d[..values.len()].copy_from_slice(values);
    d
}
fn optional(v: Option<bool>) -> u32 {
    v.map_or(0, |x| 1 + x as u32)
}
fn fit_request(item: &Item, tag: u32, offer: U, sizes: MinMaxSizes) -> [u32; 64] {
    let mut d = cold_input(&[
        tag,
        offer.raw() as u32,
        sizes.min_content.raw() as u32,
        sizes.max_content.raw() as u32,
        item.stretch as u32,
    ]);
    d[8..63].copy_from_slice(&item_words(item));
    d
}
impl Layout {
    fn text_request(
        &self,
        ctx: &StepContext<'_>,
        inline: bool,
        scanned: Option<bool>,
    ) -> [u32; 64] {
        cold_input(&[
            optional(scanned),
            self.independent as u32,
            self.resume.is_some() as u32,
            inline as u32,
            ctx.tree.children(ctx.node).len() as u32,
        ])
    }
    fn minimum_input(&self, ctx: &StepContext<'_>) -> [u32; 64] {
        let end = self.lines[self.line].end;
        let mut d = cold_input(&[self.i as u32, end as u32, 0, 0, 0, 2]);
        if let Some(it) = self.items.get(self.i) {
            d[2] = it.minimum.is_some() as u32;
            d[3] = self.targets[self.i].css.shrink.to_bits();
            d[4] = ctx.tree.style(it.node).leaf_sizing.is_replaced() as u32;
        }
        d
    }
}

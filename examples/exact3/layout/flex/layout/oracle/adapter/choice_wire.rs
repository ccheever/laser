impl Layout {
    fn choice_input(
        &self,
        _ctx: &StepContext<'_>,
        parent: &BoxStyle,
        it: &Item,
        style: &BoxStyle,
        fitted: bool,
        line_cross: U,
    ) -> Vec<u32> {
        let mut d = self.line_input(None, Some(it), &[]).to_vec();
        let min = len_words(style.min_size[0]);

        d.extend([
            parent.flex_wrap as u32,
            self.space.fragmentainer.is_some() as u32,
            availability(self.space.available[0])[0],
            fitted as u32,
            style.flex_grow.to_bits(),
            keyword_bits(style.flex_item_keywords),
            style.aspect_ratio.is_some() as u32,
            min[0],
            min[1],
            len_words(style.max_size[0])[0],
            2,
            2,
            2,
            self.ratio_block_floor as u32,
            self.fast as u32,
            it.uses_ratio_content_floor(style) as u32,
            style.leaf_sizing.is_replaced() as u32,
            line_cross.raw() as u32,
        ]);
        d
    }
}

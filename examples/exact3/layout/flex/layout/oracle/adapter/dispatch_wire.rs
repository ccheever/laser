fn event(data: &[u32]) -> [u32; 48] {
    let mut d = [0; 48];
    d[..data.len()].copy_from_slice(data);
    d
}
fn charge_input(steps: u32, limit: u32, budget: &Budget) -> [u32; 48] {
    event(&[steps, limit, budget.remaining, budget.spent])
}
fn count_words(count: u8, sole: Option<NodeKey>) -> [u32; 4] {
    [
        count as u32,
        sole.is_some() as u32,
        sole.map_or(0, |v| v.index),
        sole.map_or(0, |v| v.generation),
    ]
}
impl Layout {
    fn collect_input(
        &self,
        ctx: &StepContext<'_>,
        parent: &BoxStyle,
        node: NodeKey,
        s: &BoxStyle,
    ) -> [u32; 48] {
        let mut d = event(&[
            self.independent as u32,
            (ctx.tree.parent(node) == Some(ctx.node)) as u32,
        ]);
        d[2..6].copy_from_slice(&count_words(self.flex_count, self.sole_flex));
        d[6..13].copy_from_slice(&[
            s.flex_shrink.to_bits(),
            node.index,
            node.generation,
            self.fast as u32,
            self.admission.exit.is_some() as u32,
            ctx.tree.children(ctx.node).len() as u32,
            self.extras.as_deref().map_or(0, |e| e.ordered.len()) as u32,
        ]);
        d[16..].copy_from_slice(&crate::resume::item_request(s, parent)[..32]);
        d
    }
    fn reserve_input(&self) -> [u32; 48] {
        let ord = self.extras.as_deref().map(|e| &e.ordered);
        event(&[
            self.items.len() as u32,
            self.in_source_order.len() as u32,
            ord.map_or(0, |v| v.len()) as u32,
            self.items.capacity() as u32,
            self.targets.capacity() as u32,
            ord.and_then(|v| v.first_key_value())
                .map_or(0, |(&(order, _), _)| order as u32),
        ])
    }
    fn sole_input(&self, node: NodeKey, it: &Item, parent: &BoxStyle, s: &BoxStyle) -> [u32; 48] {
        let c = state_words(&self.c);
        event(&[
            self.c.main as u32,
            self.flex_count as u32,
            (self.sole_flex == Some(node)) as u32,
            item_words(it)[54],
            c[23],
            c[24],
            c[25],
            parent.flex_wrap as u32,
            self.space.fragmentainer.is_some() as u32,
            s.flex_grow.to_bits(),
            s.flex_shrink.to_bits(),
            keyword_bits(s.flex_item_keywords),
            s.aspect_ratio.is_some() as u32,
            s.leaf_sizing.is_replaced() as u32,
            it.axis as u32,
        ])
    }
    fn response_input(&self, ctx: &StepContext<'_>, natural: bool) -> [u32; 48] {
        let item = self.items.last().unwrap();
        let size = if let Some(Ok(FrameAnswer::Layout(id))) = &ctx.child {
            ctx.arena.with(*id, |f| f.size)
        } else {
            LayoutSize::default()
        };
        event(&[
            self.c.main as u32,
            natural as u32,
            self.proved as u32,
            (ctx.child_proof == Some(HeightProof::Unproved)) as u32,
            item.natural_cross as u32,
            item.stretch as u32,
            bits(self.c.definite),
            size.width.raw() as u32,
            size.height.raw() as u32,
            ctx.tree.style(item.node).writing.mode as u32,
            item.axis as u32,
            item.metrics.edges[item.axis].raw() as u32,
            item.deferred as u32,
            item.minimum.is_some() as u32,
        ])
    }
}
fn empty_input(ctx: &StepContext<'_>, node: NodeKey, s: &BoxStyle) -> [u32; 48] {
    event(&[
        ctx.tree.children(node).len() as u32,
        ctx.tree.text(node).len() as u32,
        ctx.tree.has_measured_leaf(node) as u32,
        s.columns.is_some() as u32,
        s.display as u32,
    ])
}
fn fit_input(item: &Item, s: &BoxStyle, fit: bool) -> [u32; 48] {
    event(&[
        fit as u32,
        item.base.is_some() as u32,
        item.minimum.is_some() as u32,
        item.deferred as u32,
        s.leaf_sizing.is_replaced() as u32,
    ])
}

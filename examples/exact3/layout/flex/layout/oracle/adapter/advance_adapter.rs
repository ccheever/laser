fn next_phase(tag: u32) -> Phase {
    match tag {
        1 => Phase::ResumeCheck,
        2 => Phase::InlineSize,
        3 => Phase::InlineSizeAnswer,
        4 => Phase::Collect,
        5 => Phase::Base,
        8 => Phase::Line,
        9 => Phase::Minimum,
        11 => Phase::MinimumAnswer,
        12 => Phase::Resolve,
        13 => Phase::Cross,
        16 => Phase::Pack,
        17 => Phase::Place,
        18 => Phase::PlaceAnswer,
        19 => Phase::Descendants,
        20 => Phase::Positioned,
        21 => Phase::ResolvePositioned,
        22 => Phase::PositionedDescendants,
        23 => Phase::Finish,
        _ => unreachable!(),
    }
}
fn advance(op: u32, d: &[u32]) -> [u32; 10] {
    let mut q = [0; 10];
    flex_k::fx_layout_advance(op, d, &mut q).unwrap();
    q
}
impl Layout {
    fn lookup(&mut self, op: u32, parent: &BoxStyle, ctx: &StepContext<'_>) -> [u32; 10] {
        let mut d = self.advance_input(parent, op);
        let mut q = advance(op, &d);
        if q[0] == 101 {
            let item = &self.items[self.i];
            let id = item.final_id.unwrap();
            let style = ctx.tree.style(item.node);
            d[164] = match q[1] {
                0 => natural_width_fragment_matches(ctx.arena, id, u(q[2]), style),
                1 => natural_fragment_matches(ctx.arena, id, u(q[2]), style),
                _ => unreachable!(),
            } as u32;
            q = advance(op, &d);
        }
        if q[5] != 0 {
            ctx.arena.release(self.take_final(self.i).unwrap());
            if op == 29 {
                self.items[self.i].natural_cross = false;
            }
        }
        q
    }
}

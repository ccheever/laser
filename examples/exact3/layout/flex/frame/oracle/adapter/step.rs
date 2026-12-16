let mut q = [0; 6];
let node = f_key(ctx.node);
let kind = self.owner.frame.question;
if !flex_k::fx_solver_step(&self.owner, node, kind, 0, budget.remaining, false, &mut q).unwrap() {
    return FrameStep::Refuse(LayoutRefusal::UnsupportedSpace);
}
if q[2] != 0 { budget.charge(1); }
if q[0] == 0 { return FrameStep::Continue; }
let parent = ctx.tree.style(ctx.node);
if q[0] == 1 {
    if let Some(early) = self.init_state(ctx, parent) { return early; }
    if !flex_k::fx_solver_step(&self.owner, node, kind, 0, budget.remaining, true, &mut q).unwrap() {
        return FrameStep::Refuse(LayoutRefusal::UnsupportedSpace);
    }
}
match (q[0], &mut self.state) {
    (2, State::Layout(layout)) => layout.step(ctx, parent, budget, q[1]),
    (3, State::Intrinsic(frame)) => Self::step_intrinsic(frame, ctx, budget, q[1]),
    _ => unreachable!(),
}

struct PositionedBox {
    original: exact_layout_block::positioned::PositionedBox,
    entry: OutOfFlow,
    cb: PositioningContainer,
    cl: LayoutSides,
}
fn save_abs(op: u64, d: &[u32], q: &[u32; 24]) {
    if !cfg!(target_arch = "wasm32") {
        let mut row = vec![op, d.len() as u64, 24];
        row.extend(d.iter().chain(q).map(|&x| x as u64));
        crate::trace::save(&row);
    }
}
impl PositionedBox {
    fn new_with_clearance(
        entry: OutOfFlow,
        solver: Solver,
        cb: PositioningContainer,
        cl: LayoutSides,
        env: EnvRevision,
        tree: &dyn LayoutTree,
    ) -> Result<Self, UnitDiagnostic> {
        let d = abs_words(entry, cb, cl, tree);
        let r = exact_layout_block::positioned::PositionedBox::new_with_clearance(
            entry, solver, cb, cl, env, tree,
        );
        let mut q = [0; 24];
        match &r {
            Ok(v) => q = v.fx_position_snapshot(),
            Err(e) => {
                q[0] = match e {
                    UnitDiagnostic::NanInput => 1,
                    UnitDiagnostic::Saturated => 2,
                    UnitDiagnostic::NeedsIntrinsicSize => 7,
                    _ => panic!(),
                }
            }
        }
        save_abs(60, &d, &q);
        r.map(|original| Self {
            original,
            entry,
            cb,
            cl,
        })
    }
    fn step(&mut self, ctx: &StepContext<'_>) -> PositionedStep {
        let mut d = abs_words(self.entry, self.cb, self.cl, ctx.tree);
        abs_answer(&mut d, ctx, &self.original.fx_position_snapshot());
        let result = self.original.step(ctx);
        let mut q = [0; 24];
        match &result {
            PositionedStep::Ask(question) => {
                q[18] = self.original.fx_position_snapshot()[18];
                match &question.kind {
                    QuestionKind::Intrinsic(v) => {
                        q[19] = 1;
                        q[20] = bits(v.percent_basis.map(|x| x.is_some()));
                        q[21] = 2 * v.definite_block.is_some() as u32;
                    }
                    QuestionKind::Layout(space) => {
                        q[19] = 2;
                        q[12] = availability(space.available[0])[1];
                    }
                    _ => unreachable!(),
                }
            }
            PositionedStep::Place(_, p) => {
                q[19] = 3;
                q[22] = p.x.raw() as u32;
                q[23] = p.y.raw() as u32;
            }
        }
        save_abs(61, &d, &q);
        result
    }
}

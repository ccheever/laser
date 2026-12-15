struct PositionedBox {
    entry: OutOfFlow,
    solver: Solver,
    cb: PositioningContainer,
    cl: LayoutSides,
    env: EnvRevision,
    state: [u32; 24],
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
        let mut state = [0; 24];
        let d = abs_words(entry, cb, cl, tree);
        let mut row = vec![0; 712+32*((d.len()-175)/7)];
        flex_k::fx_layout_positioned(60, &d, &mut row, &mut state).unwrap();
        check(state[0])?;
        Ok(Self {
            entry,
            solver,
            cb,
            cl,
            env,
            state,
        })
    }
    fn step(&mut self, ctx: &StepContext<'_>) -> PositionedStep {
        let mut d = abs_words(self.entry, self.cb, self.cl, ctx.tree);
        let id = abs_answer(&mut d, ctx, &self.state);
        let mut q = [0; 24];
        let mut row = [0; 192];
        flex_k::fx_layout_positioned(61, &d, &mut row, &mut q).unwrap();
        let node = self.entry.node;
        let writing = ctx.tree.style(node).writing;
        let env = self.env;
        self.state[18] = q[18];
        let kind = match q[19] {
            1 => QuestionKind::Intrinsic(IntrinsicInput {
                writing,
                env,
                epoch: ctx.tree.epoch(node),
                percent_basis: core::array::from_fn(|a| {
                    (q[20] & (1 << a) != 0).then_some(u(self.state[10 + a]))
                }),
                definite_block: (q[21] != 0).then_some(u(self.state[15])),
                ..Default::default()
            }),
            2 => {
                self.state[12] = q[12];
                QuestionKind::Layout(ConstraintSpace {
                    writing,
                    env,
                    available: core::array::from_fn(|a| Available::Definite(u(self.state[12 + a]))),
                    percent_basis: core::array::from_fn(|a| Some(u(self.state[10 + a]))),
                    fixed: core::array::from_fn(|a| {
                        (self.state[16] & (1 << a) != 0)
                            .then_some((u(self.state[14 + a]), Definite(true)))
                    }),
                    new_formatting_context: true,
                    ..Default::default()
                })
            }
            3 => {
                return PositionedStep::Place(
                    id.unwrap(),
                    LayoutPoint {
                        x: u(q[22]),
                        y: u(q[23]),
                    },
                )
            }
            _ => unreachable!(),
        };
        PositionedStep::Ask(Question {
            node,
            solver: self.solver,
            kind,
        })
    }
}

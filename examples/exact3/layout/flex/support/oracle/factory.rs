// Construct the same private scratch a cold job supplies, without
// changing any solver or visibility in the pinned sources.
impl ColdContext<'_> {
    pub fn fx_trial(f: impl FnOnce(&mut ColdContext<'_>), record: bool) {
        let mut leaves = Pages::default();
        let mut marks = NodeMarks::default();
        let mut pool = Default::default();
        let mut builtin = [0; 3];
        let registry = SolverRegistry::new(|_, _| Err(LayoutRefusal::UnlinkedSolver("block")));
        let mut obs = ColdObsSink::default();
        let mut cold = ColdContext::new(
            &mut leaves,
            None,
            &mut marks,
            &mut pool,
            &mut builtin,
            &registry,
            None,
            None,
            false,
            None,
            record.then_some(&mut obs),
        );
        f(&mut cold);
    }
}

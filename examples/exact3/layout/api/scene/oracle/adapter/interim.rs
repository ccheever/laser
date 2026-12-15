use crate::scene_wire as w;
use scene_k as k;
impl ConstraintSpace {
    pub fn root(available: [Available; 2], env: EnvRevision) -> Self {
        let mut words = w::space(&Self {
            available,
            env,
            ..Self::default()
        });
        assert!(k::la_scene_root(&mut words).unwrap());
        Self {
            available,
            env: EnvRevision(words[34]),
            percent_basis: [10, 12].map(|i| (words[i] != 0).then(|| w::u(words[i + 1]))),
            ..Self::default()
        }
    }
}
pub struct InterimJob<F> {
    arena: FragmentArena,
    state: [u64; 11],
    space: ConstraintSpace,
    solve: Option<F>,
}
impl<F> InterimJob<F>
where
    F: FnOnce(&FragmentArena, &ConstraintSpace) -> Vec<PublishedBox>,
{
    pub fn new(
        arena: &FragmentArena,
        base: Option<FragmentId>,
        live: NodeKey,
        node: NodeKey,
        space: ConstraintSpace,
        env: EnvRevision,
        solve: F,
    ) -> Result<Self, LayoutRefusal> {
        let mut state = [0; 11];
        if !k::la_interim_job_new(
            &mut state,
            w::opt(base.map(|v| v.0)),
            w::node(live),
            w::node(node),
            env.0,
            &w::space(&space),
        )
        .unwrap()
        {
            return Err(LayoutRefusal::UnsupportedSpace);
        }
        if let Some(id) = w::some(state[0]) {
            arena.retain(FragmentId(id))
        }
        Ok(Self {
            arena: arena.clone(),
            state,
            space,
            solve: Some(solve),
        })
    }
    pub fn step(&mut self, b: &mut Budget) -> Poll {
        let state = &mut self.state;
        if !k::la_interim_job_step(state, b.remaining, b.spent).unwrap() {
            return Poll::Yielded;
        }
        b.remaining = state[4] as u32;
        b.spent = state[5] as u32;
        let a = &self.arena;
        let mut rows = self.solve.take().unwrap()(a, &self.space);
        let published: Vec<_> = rows
            .iter()
            .flat_map(|r| {
                [
                    w::node(r.fragment.node),
                    r.fragment.index as u64,
                    w::opt(r.parent.map(|p| p.try_into().unwrap())),
                    r.origin[0].raw() as u64,
                    r.origin[1].raw() as u64,
                ]
            })
            .collect();
        let base = w::some(state[0]).map(FragmentId);
        let mut plan = vec![0; published.len()];
        let mut children = vec![0; rows.len() * 2];
        let (previous, positions, map) = base.map(|id| w::walk(a, id, None)).unwrap_or_default();
        assert!(
            k::la_interim_plan(state, &published, &previous, &positions, &map, &mut plan).unwrap()
        );
        let mut request = [0; 5];
        while k::la_interim_next(state, &plan, &mut request).unwrap() {
            let mut f = core::mem::take(&mut rows[request[0] as usize].fragment);
            let edges = &children[2 * request[1] as usize..2 * request[2] as usize];
            f.children = edges.chunks_exact(2).map(w::placed).collect();
            let space = (request[4] != 0).then(|| {
                a.intern_space(
                    &self.space,
                    &SubtreeDeps {
                        available_block: state[7],
                        percentage: [state[8], state[9]],
                        ..Default::default()
                    },
                )
            });
            if let Some(s) = space {
                f.key.0 = s;
            }
            let prior = w::some(request[3]).map(FragmentId);
            let reuse = prior.filter(|&id| {
                a.with(id, |prev| {
                    k::la_interim_reuse(&w::fragment(&f), &w::fragment(prev)).unwrap()
                })
            });
            let id = if let Some(id) = reuse {
                a.retain(id);
                id
            } else {
                a.insert(f)
            };
            if let Some(s) = space {
                a.release_space(s)
            }
            for pair in edges.chunks_exact(2) {
                a.release(FragmentId(pair[0] as u32))
            }
            k::la_interim_installed(state, &published, &mut plan, &mut children, id.0).unwrap();
        }
        let root = FragmentId(w::some(state[3]).unwrap());
        let mut job = ReceiptDiffJob::new(a, base, root);
        let receipt = loop {
            if let Some(r) = job.step(&mut Budget::new(256)) {
                break r;
            }
        };
        Poll::Done(AcceptedLayout { root, receipt })
    }
    pub fn cancel(&mut self) {
        k::la_interim_job_cancel(&mut self.state).unwrap();
        self.solve = None;
    }
}
impl<F> Drop for InterimJob<F> {
    fn drop(&mut self) {
        let mut releases = [0; 2];
        k::la_interim_job_drop(&mut self.state, &mut releases).unwrap();
        for id in releases.into_iter().filter_map(w::some) {
            self.arena.release(FragmentId(id))
        }
    }
}
pub fn absolute_boxes(
    a: &FragmentArena,
    root: FragmentId,
    origin: [LayoutPos; 2],
) -> HashMap<SceneKey, ([LayoutPos; 2], Geometry)> {
    let (records, pos, _) = w::walk(a, root, Some(origin));
    records
        .chunks_exact(22)
        .zip(pos.chunks_exact(3))
        .map(|(r, p)| {
            let (key, record) = w::read(r);
            (
                key,
                (
                    [
                        LayoutPos::from_raw(p[0] as i64),
                        LayoutPos::from_raw(p[1] as i64),
                    ],
                    record.geometry,
                ),
            )
        })
        .collect()
}
impl<F> Job for InterimJob<F>
where
    F: FnOnce(&FragmentArena, &ConstraintSpace) -> Vec<PublishedBox>,
{
    fn step(&mut self, budget: &mut Budget) -> Poll {
        InterimJob::step(self, budget)
    }
    fn deliver_shaping(
        &mut self,
        _: ShapeTicket,
        _: Result<ShapedRun, ShapeFailure>,
    ) -> Result<(), Stale> {
        if k::la_interim_job_job_deliver_shaping().unwrap() {
            Ok(())
        } else {
            Err(Stale)
        }
    }
    fn cancel(mut self) {
        InterimJob::cancel(&mut self)
    }
}

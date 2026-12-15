use exact_layout::*;

struct Fixed;
impl SolverFrame for Fixed {
    fn step(&mut self, ctx: &mut StepContext<'_>, _: &mut Budget) -> FrameStep {
        let (space, epoch) = ctx.key.unwrap();
        let mut f = [0; 4];
        assert!(txn_k::la_txn_fixed_frame(ctx.node.index, ctx.node.generation,
            space.0, epoch.0, &mut f).unwrap());
        FrameStep::Finish(FrameAnswer::Layout(ctx.arena.insert(Fragment {
            node: NodeKey { index: (f[0] >> 32) as u32, generation: f[0] as u32 },
            key: (SpaceId(f[1] as u32), Epoch(f[2])),
            size: LayoutSize { width: LayoutUnit::from_raw((f[3] >> 32) as i32),
                               height: LayoutUnit::from_raw(f[3] as i32) },
            ..Default::default()
        })))
    }
}
pub fn registry() -> SolverRegistry {
    match txn_k::la_txn_factory().unwrap() {
        1 => SolverRegistry::new(|_, _| Ok(Box::new(Fixed))),
        _ => unreachable!(),
    }
}

// Translate one producer effect at a time. The K continuation decides
// whether to poll again, expose the answer, release the job or fail.
pub fn run(tree: SimpleTree, root: NodeKey, registry: SolverRegistry) {
    let mut supplied = Some((tree, registry));
    let releases = LayoutReleases::default();
    let mut job = None;
    let mut answer = None;
    let mut start = None;
    let mut unexpected = None;
    let (mut previous, mut reply) = (0, 0);
    loop {
        let request = txn_k::la_txn_run_request(previous, reply).unwrap();
        let arg = (request >> 32) as u32;
        previous = request as u32;
        reply = match previous {
            1 => {
                let (t,r) = supplied.take().unwrap();
                job = Some(releases.job(1, 1, t, r));
                0
            }
            2 => {
                assert_eq!(arg, Solver::Block as u32);
                let result=job.as_mut().unwrap().start(root, ConstraintSpace::default(), Solver::Block);
                let failed=result.is_err();
                start=Some(result);
                u32::from(failed)
            }
            3 => match job.as_mut().unwrap().step(&mut Budget::new(arg)) {
                Poll::Yielded => 0,
                Poll::Done(a) => { answer = Some(a.root); 1 }
                poll => { unexpected=Some(poll); 2 }
            },
            4 => {
                let f = job.as_ref().unwrap().arena().get(answer.take().unwrap());
                println!("{} × {} px", f.size.width.to_f64(), f.size.height.to_f64());
                0
            }
            5 => { drop(job.take().unwrap()); 0 }
            6 => u32::from(releases.step(&mut Budget::new(arg))),
            7 => return,
            8 => {
                if let Some(poll)=unexpected.take() {panic!("unexpected poll: {poll:?}");}
                start.take().unwrap().unwrap();
                unreachable!()
            }
            _ => unreachable!(),
        };
    }
}

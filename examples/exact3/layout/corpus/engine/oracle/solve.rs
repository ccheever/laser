fn solve(job: &mut LayoutJob, root: NodeKey, slices: usize) -> Result<Solved, String> {
    let available =
        VIEWPORT.map(|px| Available::Definite(LayoutUnit::from_raw(i32::from(px) * 64)));
    let space = ConstraintSpace::root(available, EnvRevision(1));
    let mut state = [0; 3];
    let mut step = |event, value| crate::lc::lc_engine_solve(&mut state, event, value).unwrap();
    let mut accepted = None;
    let mut refusal = None;
    let mut trapped = None;
    let mut error = None;
    let mut tickets = Vec::new().into_iter();
    let mut action = match catch_unwind(AssertUnwindSafe(|| job.start(root, space, Solver::Block)))
    {
        Err(e) => {
            trapped = Some(e);
            step(6, 0)
        }
        Ok(Err(r)) => {
            refusal = Some(r);
            step(5, 0)
        }
        Ok(Ok(_)) => step(0, slices as u64),
    };
    loop {
        action = match action {
            0 => match catch_unwind(AssertUnwindSafe(|| job.step(&mut Budget::new(4096)))) {
                Err(e) => {
                    trapped = Some(e);
                    step(6, 0)
                }
                Ok(Poll::Done(a)) => {
                    accepted = Some(a.root);
                    step(4, 0)
                }
                Ok(Poll::Refused(r)) => {
                    refusal = Some(r);
                    step(5, 0)
                }
                Ok(Poll::Yielded) => step(1, 0),
                Ok(Poll::NeedsShaping(b)) => {
                    tickets = b.requests.into_iter().collect::<Vec<_>>().into_iter();
                    step(2, tickets.len() as u64)
                }
            },
            1 => {
                let (ticket, input) = tickets.next().unwrap();
                match shape(&input.request()) {
                    Err(e) => {
                        error = Some(e);
                        step(7, 0)
                    }
                    Ok(run) => match job.deliver_shaping(ticket, Ok(run)) {
                        Err(e) => {
                            error = Some(format!("the job refused its own shaping reply: {e:?}"));
                            step(8, 0)
                        }
                        Ok(_) => step(3, 0),
                    },
                }
            }
            2 => return Ok(Solved::Done(accepted.unwrap())),
            3 => return Ok(Solved::Refused(refusal.unwrap())),
            4 => return Ok(Solved::Trapped(panic_text(trapped.unwrap()))),
            5 => {
                return Err(format!(
                    "the harness's budget of {slices} slices ended before the layout did"
                ));
            }
            6 | 7 => return Err(error.unwrap()),
            _ => panic!("invalid job action"),
        };
    }
}

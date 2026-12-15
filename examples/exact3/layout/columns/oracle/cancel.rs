// Appended to dispatch.rs in the disposable bypass test driver.
#[test]
fn cancel_at_each_yield() {
    for credits in 1..1024 {
        let (mut job, root) = fixture(true, true);
        let space = ConstraintSpace::root([Available::MaxContent; 2], EnvRevision(0));
        job.start(root, space, Solver::Block).unwrap();
        let mut done = false;
        for _ in 0..credits {
            match job.step(&mut Budget::new(1)) {
                Poll::Done(_) => {
                    done = true;
                    break;
                }
                Poll::Yielded => (),
                other => panic!("{other:?}"),
            }
        }
        let arena = job.arena().clone();
        job.cancel();
        let releases = job.retire();
        assert!(releases.step(&mut Budget::new(u32::MAX)));
        arena.release_queue().drain(usize::MAX);
        assert_eq!(arena.fragment_count(), 0, "cancel after {credits}");
        if done {
            return;
        }
    }
    panic!("layout did not finish");
}

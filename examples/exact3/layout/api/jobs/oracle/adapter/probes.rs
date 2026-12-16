// Appended only to disposable job/cold.rs after the stock suites finish.
// Run the same edge cases in a fresh reference mirror and in the adapter.
#[cfg(test)]
mod jobs_audit {
    use super::*;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    struct Frame;
    impl SolverFrame for Frame {
        fn step(&mut self, _: &mut StepContext<'_>, _: &mut Budget) -> FrameStep {
            FrameStep::Continue
        }
        fn allows_cold_inline_dispatch(&self) -> bool {
            true
        }
        fn prepare_for_pool(&mut self) -> bool {
            true
        }
    }

    fn sample() -> (LayoutJob, NodeKey) {
        let mut tree = SimpleTree::default();
        let node = tree.insert(None, Default::default());
        (
            LayoutJob::new(3, 4, tree, SolverRegistry::new(|_, _| Ok(Box::new(Frame)))),
            node,
        )
    }

    #[test]
    fn accepted_root_moves() {
        let (mut j, n) = sample();
        let counts=&mut j.state.patched_above;
        for _ in 0..2 {
            *counts.get_or_insert_with(n, || 0) += 1;
        }
        assert!(counts.contains_key(&n));
        assert_eq!(counts.pop(),Some(2));
        assert_eq!(counts.pop(),None);
        let roots=&mut j.state.accepted_roots;
        let zero=(SpaceId(0),Solver::Block,FragmentId(0));
        let replacement=(SpaceId(9),Solver::Grid,FragmentId(27));
        assert_eq!(roots.insert(n,zero),None);
        assert!(roots.contains_key(&n),"accepted root missing");
        assert!(!roots.contains_key(&NodeKey{generation:n.generation+1,..n}));
        assert_eq!(roots.insert(n,replacement),Some(zero));
        assert_eq!(roots.remove(&n),Some(replacement));
        assert_eq!(roots.pop(),None);
        assert_eq!(roots.insert(n,zero),None);
        assert_eq!(roots.pop(),Some(zero));
    }

    #[test]
    fn stack_across_pages() {
        let (_, node) = sample();
        let mut w = Work::default();
        for limit in [4097u64, 8193] {
            for i in 1..=limit {
                w.stack.push(ActiveFrame {
                    solver_id: Solver::Block, node,
                    caller: Some((node, Solver::Grid, Epoch(i), i << 32)),
                    run_serial: i, input: CacheInput::Box(CacheKind::Layout, SpaceId(0), Epoch(i)),
                    solver: Box::new(Frame), shaping: Vec::new(), provisional: None,
                });
            }
            for i in (1..=limit).rev() {
                assert_eq!(w.stack.last().unwrap().run_serial, i);
                assert_eq!(w.stack.pop().unwrap().caller.unwrap().3, i << 32);
            }
            assert!(w.stack.pop().is_none());
        }
    }

    #[test]
    fn frame_loan() {
        let (mut j,n)=sample();
        j.start(n, Default::default(), Solver::Block).unwrap();
        let mut budget=Budget::new(1);
        assert!(matches!(j.state.step_frame(&j.tree,&mut budget),FrameStep::Continue));
        assert_eq!((budget.remaining,budget.spent),(0,1));
    }

    #[test]
    fn cold_root_and_cancellation() {
        let (mut j, n) = sample();
        j.start(n, Default::default(), Solver::Block).unwrap();
        let mut w = j.state.current.take().unwrap();
        let kind = QuestionKind::Layout(Default::default());
        w.record_observations = false;
        assert!(j.try_root_cold(&mut w,kind,&mut Budget::new(3)).is_none());
        assert!(w.cold_declined.contains(&n));
        j.state.current = Some(w);
        j.cancel();
        assert_eq!(j.consecutive_cancellations(), 1);
        j.cancel();
        assert_eq!(j.consecutive_cancellations(), 1);
    }

    #[test]
    fn credit_and_exhaustion() {
        let c = LayoutCheckpoints::default();
        let mut b = Budget::new(4);
        let mut future = std::pin::pin!(async {
            c.charge().await;
            c.charge().await;
        });
        assert!(c.poll(future.as_mut(), &mut b).is_pending());
        assert_eq!((b.remaining, b.spent), (3, 1));
        assert!(c.poll(future.as_mut(), &mut b).is_ready());
        assert_eq!((b.remaining, b.spent), (2, 2));
        let err = catch_unwind(AssertUnwindSafe(|| {
            c.run_to_completion(std::pin::pin!(c.charge()), &mut Budget::new(0))
        }))
        .unwrap_err();
        assert_eq!(
            err.downcast_ref::<&str>().copied(),
            Some("checkpointed operation exhausted budget")
        );
    }

    #[test]
    fn busy_before_exhaustion_and_writes_before_panic() {
        let (mut j, n) = sample();
        j.state.serial = u64::MAX;
        j.state.current = Some(Box::default());
        j.writes.push_back(Box::new(|_| {}));
        assert!(matches!(
            j.start(n, Default::default(), Solver::Block),
            Err(LayoutRefusal::Busy)
        ));
        assert_eq!(j.queued_writes(), 1);
        j.state.current = None;
        let err = catch_unwind(AssertUnwindSafe(|| {
            j.start(n, Default::default(), Solver::Block)
        }))
        .unwrap_err();
        let message = err
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| err.downcast_ref::<&str>().copied());
        assert_eq!(message, Some("job counter exhausted"));
        assert_eq!(j.queued_writes(), 0);
        assert_eq!(j.state.serial, u64::MAX);
    }

    #[test]
    fn captured_writes_wrap_grow_and_reuse() {
        let (mut j, _) = sample();
        let calls = std::rc::Rc::new(std::cell::Cell::new(0usize));
        let mut issued = 0;
        for (push, pop) in [(4097, 4096), (8193, 8194), (4097, 4097)] {
            for _ in 0..push {
                let position = issued;
                let calls = calls.clone();
                j.writes.push_back(Box::new(move |_| {
                    assert_eq!(calls.get(), position);
                    calls.set(position + 1);
                }));
                issued += 1;
            }
            for _ in 0..pop {
                j.writes.pop_front().unwrap()(&mut j.tree);
            }
            assert_eq!(j.queued_writes(), issued - calls.get());
        }
        assert_eq!(calls.get(), issued);
    }

    #[test]
    fn release_unsealed_post() {
        let (mut j, n) = sample();
        j.start(n, Default::default(), Solver::Block).unwrap();
        let mut w = j.state.current.take().unwrap();
        j.start_post(&mut w, vec![]);
        assert!(w.posting.is_some());
        assert!(!w.retire_one(&j.state.arena));
        assert!(w.posting.is_none());
    }

    #[test]
    fn empty_cold_drain() {
        let (mut j, _) = sample();
        j.state.pass_serial = u64::MAX;
        let mut w = Work::default();
        assert_eq!(j.drain_cold_observations(&mut w, CacheKind::Measure), 0);
        assert_eq!(j.drain_cold_observations(&mut w, CacheKind::Layout), 1);
        assert_eq!(j.state.pass_serial, 1);
    }

    #[test]
    fn retire_patch_with_live_tree() {
        let (mut j, n) = sample();
        j.state.caches.cache_for(&j.state.arena, n).observed =
            Some(Box::new(crate::incremental::ObservedNode {
                has_patched_descendant: true, ..Default::default()
            }));
        let epoch = j.retire_patched_slow(n);
        assert_eq!(epoch, j.tree.epoch(n));
        assert!(!j.state.caches.observation(&n).unwrap().has_patched_descendant);
    }

    #[test]
    fn reuse_cleared_marks() {
        let (j, n) = sample();
        let mut marks = NodeMarks::default();
        assert!(marks.insert(n));
        marks.clear();
        assert!(marks.is_empty());
        assert!(marks.insert(n));
        marks.reclaim(&j.state.arena);
        assert!(!marks.contains(&n));
        assert!(marks.insert(n));
    }

    #[test]
    fn deferred_turn_and_shaper() {
        let (mut j, n) = sample();
        for _ in 0..65 {
            j.writes.push_back(Box::new(|_| {}));
        }
        j.start(n, Default::default(), Solver::Block).unwrap();
        assert_eq!(j.queued_writes(), 1);
        assert!(matches!(j.step(&mut Budget::new(3)), Poll::Yielded));
        assert_eq!(j.queued_writes(), 0);
        let mut w = j.state.current.take().unwrap();
        assert!(!j.shape_sync(&mut w, vec![]));
        j.set_shaper(Some(Box::new(DeterministicShaper::default())));
        let input = ShapeInput {
            paragraph: "ab".into(),
            target: 0..2,
            context: 0..2,
            font: FontId(4),
            features: FeatureSetId(0),
            level: BidiLevel(0),
            script: Script(0),
            lang: Lang(0),
            metric_revision: 1,
        };
        let mut invalid = input.clone();
        invalid.target = 0..3;
        assert!(j.shape_sync(&mut w, vec![(n, input.clone()), (n, invalid)]));
        let frame = w.stack.last().unwrap();
        assert!(frame.shaping[0].is_ok());
        assert!(matches!(frame.shaping[1], Err(ShapeFailure::InvalidReply)));
        assert_eq!(frame.provisional, Some(EstimateRevision(j.state.serial)));
        j.set_shaper(None);
        let mut lookup = LineIntern::of(vec![LineRecord::default()]);
        let id = j
            .arena()
            .poll_lines(&mut lookup, &mut Budget::new(u32::MAX))
            .unwrap();
        assert_eq!(j.with_lines(id, |lines| lines.len()), 1);
        j.arena().release_lines(id);
        j.start_post(&mut w, vec![(n, input.clone())]);
        assert_eq!(j.post(&mut w).unwrap().requests.len(), 1);
        j.start_post(&mut w, vec![(n, input.clone())]);
        let duplicate = catch_unwind(AssertUnwindSafe(|| j.post(&mut w)))
            .err()
            .unwrap();
        let message = duplicate
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| duplicate.downcast_ref::<&str>().copied());
        assert_eq!(
            message,
            Some("assertion failed: tables.pending.insert(job_id, self.tickets).is_none()")
        );
        w.next_run = u32::MAX;
        j.start_post(&mut w, vec![(n, input)]);
        let err = catch_unwind(AssertUnwindSafe(|| j.post(&mut w)))
            .err()
            .unwrap();
        let message = err
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| err.downcast_ref::<&str>().copied());
        assert_eq!(message, Some("job run index exhausted"));
        assert_eq!(w.next_run, u32::MAX);
    }

    #[test]
    fn cold_attempt_and_bookmark() {
        let (mut j, n) = sample();
        let mut work = Work::default();
        let id = j.state.arena.insert(Fragment {
            node: n,
            ..Default::default()
        });

        j.state.bookmarks.keep(&j.state.arena, n, id, 1);
        j.state.bookmarks.get_mut(&n).unwrap().changed(9,3);
        for child in [usize::MAX,7,3,7,0] {j.state.bookmarks.overlay(&n,child);}
        let mut cold = ColdContext::new(
            &mut j.state.leaf_memos,
            None,
            &mut work.cold_declined,
            &mut work.frame_pool,
            &mut work.builtin_solvers,
            &j.registry,
            None,
            None,
            false,
            Some(&j.state.bookmarks),
            Some(&mut work.cold_obs),
        );
        cold.record_bookmark(n,id,1);
        cold.record_bookmark(n,id,2);
        cold.record_bookmark(n,id,0);
        assert_eq!(cold.obs_mark(),(0,2));
        assert!(!cold.has_builtin_leaf());
        assert!(!cold.has_patched(n));
        assert!(cold.has_builtin(Solver::Block));
        cold.truncate_obs((0,1));
        assert_eq!(cold.obs_mark(),(0,1));
        cold.truncate_obs((0,0));
        assert_eq!(cold.bookmark_dirty(n,id),Some((9,3)),"matched bookmark required");
        assert_eq!(cold.bookmark_overlays(n,id).unwrap().iter().copied().collect::<Vec<_>>(),[0,3,7,usize::MAX]);
        assert!(cold.bookmark_overlays(n, FragmentId(id.0 + 1)).is_none());
        assert_eq!(cold.alloc_serial(), 1);
        let ctx = StepContext {
            prior: None,
            tree: &j.tree,
            arena: &j.state.arena,
            node: n,
            key: None,
            child: None,
            child_proof: None,
            provisional: None,
            shaping: &[],
            inline_cache: None,
        };
        assert!(
            cold.try_answer(
                Solver::Block,
                &QuestionKind::Layout(Default::default()),
                &ctx,
                None,
                &mut Budget::new(2)
            )
            .is_none()
        );
        assert!(cold.is_declined(n));
        assert_eq!(cold.pool[0].len(), 1);
        assert_eq!(cold.obs_mark(), (0, 0));
        j.state.bookmarks.clear(&j.state.arena);
        j.state.arena.release(id);
    }

    #[test]
    fn cold_selection() {
        let (mut j, n) = sample();
        let mut w = Work::default();
        w.recycle_frame(Solver::Block, Box::new(Frame));
        assert_eq!(w.frame_pool[0].len(), 1);
        assert!(w.cold_declined.is_empty());
        w.cold_declined.insert(n);
        assert_eq!(w.cold_declined.len(), 1);
        let missing = NodeKey { generation: n.generation.wrapping_add(1), ..n };
        let other = NodeKey { index: n.index.wrapping_add(1), ..n };
        let accepted = j.state.arena.insert(Fragment { node: n, ..Default::default() });
        let live = j.state.arena.insert(Fragment { node: n, ..Default::default() });
        let mut patches = Pages::default();
        patches.insert(n, (live, Vec::new()));
        let caches = &mut j.state.caches;
        caches.cache_for(&j.state.arena, n).observed = Some(Box::new(crate::incremental::ObservedNode {
            accepted: Some(accepted), run_serial: u64::MAX, ..Default::default()
        }));
        caches.cache_for(&j.state.arena, other).observed = Some(Default::default());
        let mut cold = ColdContext::new(
            &mut j.state.leaf_memos, None, &mut w.cold_declined, &mut w.frame_pool,
            &mut w.builtin_solvers, &j.registry, Some(caches), None, true, None, None,
        );
        assert!(cold.has_builtin(Solver::Block));
        assert_eq!(cold.prev_serial(n), Some(u64::MAX));
        assert_eq!(cold.prev_serial(other), None);
        assert_eq!(cold.prev_serial(missing), None);
        assert_eq!(cold.patched_fragment(missing), None);
        assert_eq!(cold.patched_fragment(n), Some(accepted));
        cold.patched_live = Some(&patches);
        assert_eq!(cold.patched_fragment(n), Some(live));
        cold.caches = None;
        assert_eq!(cold.patched_fragment(n), Some(live));
        assert_eq!(cold.prev_serial(n), None);
        assert!(!cold.take_transient_decline());
        cold.mark_transient_decline();
        cold.mark_transient_decline();
        assert!(cold.take_transient_decline());
        assert!(!cold.take_transient_decline());
        j.state.arena.release(live);
    }

    #[test]
    fn cold_pages() {
        let (mut j, node) = sample();
        let mut work = Work::default();
        let mut cold = ColdContext::new(
            &mut j.state.leaf_memos, None, &mut work.cold_declined, &mut work.frame_pool,
            &mut work.builtin_solvers, &j.registry, None, None, false, None, Some(&mut work.cold_obs),
        );
        for i in 1..=8193u32 {
            let serial = u64::from(i) << 32;
            cold.record_bookmark(node, FragmentId(i), serial);
            cold.record_obs(ColdObs {
                parent: node, parent_solver: Solver::Grid, parent_run: serial, child: node,
                child_solver: Solver::Flex, child_run: Some(serial+1), fragment: FragmentId(i),
                space: SpaceId(i), ineligible: true, measure_unconstrained_block: true,
                intrinsic_sizes: None,
            });
        }
        cold.truncate_obs((4096, 4097));
        cold.record_bookmark(node, FragmentId(5), u64::MAX);
        assert_eq!(cold.obs_mark(), (4096, 4098));
        cold.truncate_obs((usize::MAX, usize::MAX));
        let sink = &mut work.cold_obs;
        for (i, rec) in sink.records.drain(..).enumerate() {
            assert_eq!(rec.parent_run, (i as u64 + 1) << 32);
            assert_eq!(rec.child_run, Some(rec.parent_run+1));
            assert_eq!(rec.space, SpaceId(i as u32+1));
            assert!(rec.ineligible && rec.measure_unconstrained_block);
        }
        let mut marks = sink.bookmarks.drain(..);
        for i in 1..=4097u32 {
            assert_eq!(marks.next(), Some((node, FragmentId(i), u64::from(i)<<32)));
        }
        assert_eq!(marks.next(), Some((node, FragmentId(5), u64::MAX)));
        assert_eq!(marks.next(), None);
    }

    #[test]
    fn seed_and_drain() {
        let (mut j, parent) = sample();
        let child = j.tree.insert(
            Some(parent),
            BoxStyle {
                display: Display::Block,
                ..Default::default()
            },
        );
        let space = j.state.arena.intern_space(
            &ConstraintSpace {
                env: EnvRevision(8),
                ..Default::default()
            },
            &SubtreeDeps::default(),
        );
        assert_ne!(space, SpaceId::default());
        let epoch = j.tree.epoch(child);
        let id = j.state.arena.insert(Fragment {
            node: child,
            key: (space, epoch),
            ..Default::default()
        });
        let root = j.state.arena.insert(Fragment {
            node: parent,
            children: vec![PlacedChild {
                fragment: id,
                offset: Default::default(),
            }]
            .into(),
            ..Default::default()
        });
        j.seed_caches_along_dirty_path(root, true, &mut Vec::new());
        assert!(
            j.state
                .caches
                .get(&child)
                .unwrap()
                .lookup(Solver::Block, CacheKind::Layout, (space, epoch))
                .is_some()
        );
        let mut work = Work::default();
        work.cold_obs.last_serial = 2;
        work.cold_obs.pass_serial = 2;
        let mut cold = ColdContext::new(
            &mut j.state.leaf_memos, None, &mut work.cold_declined, &mut work.frame_pool,
            &mut work.builtin_solvers, &j.registry, None, None, false, None, Some(&mut work.cold_obs),
        );
        cold.record_obs(ColdObs {
            parent,
            parent_solver: Solver::Block,
            parent_run: 2,
            child,
            child_solver: Solver::Block,
            child_run: Some(1),
            fragment: id,
            space,
            ineligible: false,
            measure_unconstrained_block: false,
            intrinsic_sizes: None,
        });
        assert_eq!(j.drain_cold_observations(&mut work, CacheKind::Layout), 2);
        assert_eq!(work.cold_obs.drained_questions, 1);
        j.state.arena.release(root);
    }

    #[test]
    fn standing_text_boundary() {
        let requests = [65535, 65536, 65537].map(|size| {
            let (mut j, n) = sample();
            j.start(n, Default::default(), Solver::Block).unwrap();
            let mut w = j.state.current.take().unwrap();
            let input = |metric_revision| ShapeInput {
                paragraph: "x".repeat(size).into(),
                target: 0..1,
                context: 0..size,
                font: FontId(4),
                features: FeatureSetId(0),
                level: BidiLevel(0),
                script: Script(0),
                lang: Lang(0),
                metric_revision,
            };
            let mut first = input(1);
            let second = input(2);
            assert!(!first.paragraph.ptr_eq(&second.paragraph));
            j.start_post(&mut w, vec![(n, second), (n, first.clone())]);
            assert_eq!((w.requested,w.received),(2,0));
            let batch = j.post(&mut w).unwrap();
            assert_eq!(batch.requests.len(), 2);
            j.state.current = Some(w);
            // Revision 1 establishes the standing allocation before 2 arrives.
            for (ticket, shape) in batch.requests.into_iter().rev() {
                let reply = DeterministicShaper::default().shape(&shape.request());
                j.deliver_shaping(ticket, Ok(reply)).unwrap();
            }
            let mut w = j.state.current.take().unwrap();
            first.metric_revision = 2;
            j.start_post(&mut w, vec![(n, first)]);
            let count = j.post(&mut w).unwrap().requests.len();
            j.state.current = Some(w);
            count
        });
        assert_eq!(requests, [0, 0, 1], "standing text adoption boundary");
    }

    #[test]
    fn reuse_equal_allocations() {
        let (mut j, n) = sample();
        j.start(n, Default::default(), Solver::Block).unwrap();
        let mut w = j.state.current.take().unwrap();
        let input = || ShapeInput {
            paragraph: String::from("same text").into(),
            target: 0..9,
            context: 0..9,
            font: FontId(4),
            features: FeatureSetId(0),
            level: BidiLevel(0),
            script: Script(0),
            lang: Lang(0),
            metric_revision: 1,
        };
        j.start_post(&mut w, vec![(n, input())]);
        let (ticket, shape) = j
            .post(&mut w)
            .unwrap()
            .requests
            .pop()
            .expect("one initial request");
        let reply = DeterministicShaper::default().shape(&shape.request());
        j.state.current = Some(w);
        j.deliver_shaping(ticket, Ok(reply)).unwrap();
        let mut w = j.state.current.take().unwrap();
        let fresh = input();
        assert!(!fresh.paragraph.ptr_eq(&shape.paragraph));
        j.start_post(&mut w, vec![(n, fresh)]);
        let batch = j.post(&mut w).unwrap();
        assert!(
            batch.requests.is_empty(),
            "equal allocation must reuse the checked shape"
        );
        assert_eq!(w.received, 1);
        j.state.current = Some(w);
    }

    #[test]
    fn release_requires_credit() {
        let owner = LayoutReleases::default();
        drop(owner.job(
            1,
            1,
            SimpleTree::default(),
            SolverRegistry::new(|_, _| Ok(Box::new(Frame))),
        ));
        assert!(
            !owner.step(&mut Budget::new(0)),
            "waiting release requires credit"
        );
        assert!(owner.step(&mut Budget::new(8)));
    }

    #[test]
    fn bounded_directories() {
        let owner = LayoutReleases::default();
        for id in 0..1000 {
            let open = || {
                owner.job(
                    1,
                    id,
                    SimpleTree::default(),
                    SolverRegistry::new(|_, _| Ok(Box::new(Frame))),
                )
            };
            let pair = (open(), open());
            drop(pair);
            assert!(owner.step(&mut Budget::new(64)));
            // CHECK_RELEASE_SIZE
        }
        let (mut j, n) = sample();
        j.start(n, Default::default(), Solver::Block).unwrap();
        for batch in 0..500 {
            let mut w = j.state.current.take().unwrap();
            let inputs = (0..8)
                .map(|i| {
                    (
                        n,
                        ShapeInput {
                            paragraph: String::from("t").into(),
                            target: 0..1,
                            context: 0..1,
                            font: FontId(4),
                            features: FeatureSetId(0),
                            level: BidiLevel(0),
                            script: Script(0),
                            lang: Lang(0),
                            metric_revision: 8 * batch + i,
                        },
                    )
                })
                .collect();
            j.start_post(&mut w, inputs);
            let requests = j.post(&mut w).unwrap().requests;
            assert_eq!(requests.len(), 8);
            j.state.current = Some(w);
            for (ticket, _) in requests {
                j.deliver_shaping(ticket, Err(ShapeFailure::Unavailable))
                    .unwrap();
            }
            assert_eq!(j.state.current.as_ref().unwrap().received, 8);
            // CHECK_TICKET_SIZE
        }
    }

    #[test]
    fn provisional_precedence() {
        for own in [None, Some(EstimateRevision(4))] {
            let (mut j, n) = sample();
            let arena = &j.state.arena;
            let space = arena.intern_space(
                &ConstraintSpace {
                    env: EnvRevision(8),
                    ..Default::default()
                },
                &SubtreeDeps::default(),
            );
            let epoch = Epoch(1u64 << 35);
            let id = arena.insert(Fragment {
                node: n,
                key: (space, epoch),
                provisional: own,
                ..Default::default()
            });
            let cache = j.state.caches.cache_for(arena, n);
            let inherited = Some(EstimateRevision(9));
            let (_, revision, answer) = LayoutJob::<SimpleTree>::finish_provisional(
                arena,
                cache,
                Solver::Block,
                CacheKind::Layout,
                id,
                space,
                epoch,
                inherited,
                true,
            );
            let FrameAnswer::Layout(after) = answer else {
                panic!()
            };
            assert_eq!(revision, own.or(inherited));
            assert_eq!(after == id, own.is_some());
            assert_eq!(arena.with(after, |f| f.provisional), revision);
            arena.release(after);
        }
    }

    #[test]
    fn cache_owner() {
        struct Table<const N: usize>(Rc<core::cell::Cell<usize>>, Rc<core::cell::Cell<usize>>);
        impl<const N: usize> InlineCacheTable for Table<N> {
            fn as_any_mut(&mut self) -> &mut dyn core::any::Any { self.1.set(self.1.get()+1); self }
            fn close(self: Box<Self>, _: &FragmentArena) { self.0.set(self.0.get()+N); }
        }
        let (mut job, _) = sample();
        let state = &mut job.state;
        let slot = &mut state.inline_cache;
        let count = Rc::new(core::cell::Cell::new(0));
        let visits = Rc::new(core::cell::Cell::new(0));
        assert_eq!(slot.with_if_present::<Table<3>, _>(|_| 9), None);
        assert!(catch_unwind(AssertUnwindSafe(|| slot.with_or_init::<Table<3>, _>(
            || panic!("constructor"), |_| ()))).is_err());
        assert_eq!(slot.with_or_init(|| Table::<3>(count.clone(),visits.clone()), |_| 7), 7);
        assert_eq!(slot.with_if_present::<Table<3>, _>(|_| 9), Some(9));
        assert_eq!(slot.with_if_present::<Table<4>, _>(|_| 5), None);
        assert!(catch_unwind(AssertUnwindSafe(|| slot.with_or_init(
            || Table::<4>(count.clone(),visits.clone()), |_| ()))).is_err());
        slot.close(&state.arena);
        slot.close(&state.arena);
        assert_eq!(count.get(), 3);
        slot.with_or_init(|| Table::<4>(count.clone(),visits.clone()), |_| ());
        slot.close(&state.arena);
        assert_eq!(count.get(), 7);
        assert_eq!(visits.get(), 5);
    }

    #[test]
    fn sink_pass() {
        let mut sink=ColdObsSink::default();
        sink.pass_serial=u64::MAX;
        sink.drained_questions=8;
        sink.last_serial=9;
        sink.clear();
        assert_eq!((sink.pass_serial,sink.last_serial),(u64::MAX,0));
        sink.reset(45);
        assert_eq!((sink.pass_serial,sink.last_serial),(45,0));
        assert_eq!(sink.take_counts(),(8,0));
        assert_eq!(sink.take_counts(),(0,0));
    }
}

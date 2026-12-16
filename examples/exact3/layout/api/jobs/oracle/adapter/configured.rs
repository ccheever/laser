    struct Probe(jobs_k::probe_page::host::Session);
    impl Probe {
        fn capture(child: NodeKey, kind: &QuestionKind) -> Self {
            let tag = match kind {
                QuestionKind::Layout(v) if *v == Default::default() => 0,
                QuestionKind::Measure(v) if *v == Default::default() => 1,
                QuestionKind::Intrinsic(v) if *v == Default::default() => 2,
                _ => panic!("unexpected question in configured fixture"),
            };
            let mut session = jobs_k::probe_page::host::Session::new(1).unwrap();
            session.create(0).unwrap();
            assert_eq!(session.la_jobs_capture_probe(0, child.index, child.generation, tag).unwrap(), 1);
            Self(session)
        }
    }
    impl SolverFrame for Probe {
        fn step(&mut self, _: &mut StepContext<'_>, _: &mut Budget) -> FrameStep {
            let mut row = [0; 3];
            let action = self.0.la_jobs_ask_probe(0, &mut row).unwrap();
            let kind = match row[2] {
                0 => QuestionKind::Layout(Default::default()),
                1 => QuestionKind::Measure(Default::default()),
                2 => QuestionKind::Intrinsic(Default::default()),
                _ => unreachable!(),
            };
            let solver = match action {
                1 => Solver::Flex,
                2 => Solver::Grid,
                3 => panic!("grid reused the flex answer for {kind:?}"),
                _ => panic!("missing configured question"),
            };
            FrameStep::Ask(Question {
                node: NodeKey { index: row[0] as u32, generation: row[1] as u32 },
                solver,
                kind,
            })
        }
    }

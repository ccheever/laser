    fn pending(&self) -> u64 {
        self.engine.lifecycle_posted_len() as u64
    }

    fn run_next(&mut self) -> Verdict {
        let before = self.pending();
        let mut words = [0; 3];
        match k::ce_lifecycle_next(&mut self.queue, before, &mut words).unwrap() {
            1 => {
                let verdict = self.run_publisher();
                if k::ce_lifecycle_recount(&self.queue).unwrap() {
                    let after = self.pending();
                    assert!(k::ce_lifecycle_after(&mut self.queue, before, after).unwrap());
                }
                verdict
            }
            2 => {
                let [width, height, font] = words.map(f32::from_bits);
                self.drive(|engine, _| engine.apply_posted_viewport(Viewport { width, height, font }))
            }
            3 => Verdict::Suspended,
            other => panic!("bad lifecycle action {other}"),
        }
    }

    fn drain_before_direct(&mut self) -> Result<(), Verdict> {
        let mut token = 0;
        let mut prior = [0; 2];
        let mut pending = 0;
        let mut verdict = None;
        loop {
            token = k::ce_lifecycle_drain(&self.queue, P::SCOPED_INPUT, token, pending, &mut prior).unwrap();
            match token {
                0 => return Ok(()),
                1 => verdict = Some(self.run_next()),
                2 => pending = self.pending(),
                3 => return Err(verdict.unwrap()),
                _ => panic!("bad lifecycle storage"),
            }
        }
    }
}

impl<E: CoreLifecycle, P: LifecyclePublisher<E>> SessionLifecycle for Lifecycle<E, P> {
    fn post_session_activity(&mut self, activity: SessionActivity) -> Verdict {
        let tag = match activity {
            SessionActivity::Running => 0,
            SessionActivity::Suspended => 1,
        };
        match k::ce_lifecycle_post_session_activity(&mut self.queue, tag).unwrap() {
            0 => Verdict::Accepted,
            1 => Verdict::OutOfOrder,
            256 => self.record(SessionInput::Activity(activity)),
            other => panic!("bad lifecycle activity {other}"),
        }
    }

    fn post_viewport(&mut self, viewport: Viewport) -> Verdict {
        match k::ce_lifecycle_admit_viewport(
            &self.queue,
            viewport.width.to_bits(),
            viewport.height.to_bits(),
            viewport.font.to_bits(),
        ).unwrap() {
            0 => {}
            4 => return Verdict::QueueFull,
            5 => return Verdict::AppRefused,
            other => panic!("bad viewport storage {other}"),
        }
        let pending = self.pending();
        match k::ce_lifecycle_post_viewport(
            &mut self.queue,
            pending,
            viewport.width.to_bits(),
            viewport.height.to_bits(),
            viewport.font.to_bits(),
        ).unwrap() {
            3 => Verdict::Queued,
            4 => Verdict::QueueFull,
            5 => Verdict::AppRefused,
            other => panic!("bad lifecycle viewport {other}"),
        }
    }
}

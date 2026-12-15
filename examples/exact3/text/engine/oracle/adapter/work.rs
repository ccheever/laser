    pub(crate) fn loan(&self) -> engine_k::TeWork {
        engine_k::TeWork {
            steps: self.steps,
            scheduled: self.can_wait_for_shaping as u8,
            releases: u32::MAX,
        }
    }

    #[inline]
    pub(crate) fn due(&mut self) -> bool {
        self.due_chunk(1)
    }

    #[inline]
    pub(crate) fn due_chunk(&mut self, n: usize) -> bool {
        let mut w = self.loan();
        let due = engine_k::te_work_due_chunk(&mut w, n.try_into().unwrap()).unwrap();
        self.steps = w.steps;
        due
    }

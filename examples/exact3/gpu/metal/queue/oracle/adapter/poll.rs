    fn pending_sources(&self) -> [bool; 4] {
        let (f, t, r) = (
            !self.flight.is_empty(),
            !self.retired.is_empty(),
            !self.replies.is_empty(),
        );
        [f, t, r, !f && !t && !r && self.feedback.has_pending()]
    }
    pub fn has_pending_work(&self) -> bool {
        let [f, t, r, b] = self.pending_sources();
        gm_queue::gm_queue_deadline(f, t, r, b, true, false, 0, &mut [0]).unwrap() != 0
    }
    pub(crate) fn poll_deadline(&self) -> Option<u64> {
        let old = self.next_poll.get();
        let [f, t, r, b] = self.pending_sources();
        let mut due = [old.unwrap_or_default()];
        let mut status =
            gm_queue::gm_queue_deadline(f, t, r, b, old.is_some(), false, 0, &mut due).unwrap();
        if status == 2 {
            status =
                gm_queue::gm_queue_deadline(f, t, r, b, false, true, ffi::host_time_ns(), &mut due)
                    .unwrap();
        }
        let result = (status == 1).then_some(due[0]);
        self.next_poll.set(result);
        result
    }

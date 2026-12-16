    fn poll_by(&self, d: &PacedVulkanDevice) -> Option<u64> {
        let mut q = [0; 13];
        q[0] = (!d.replies.is_empty()) as u64;
        q[1] = d.loss.is_some() as u64;
        q[2] = d.launch.kept.warming() as u64;
        q[3] = d.cx.warming_lost() as u64;
        q[4] = (!d.flight.is_empty()) as u64;
        q[5] = (!d.faults.is_empty()) as u64;
        let mut observer = d.mode.deadlines.borrow_mut();
        let same = observer.as_ptr() == Rc::as_ptr(&self.poll_deadline);
        q[6] = same as u64;
        let saved = self.poll_deadline.get();
        q[7] = saved.is_some() as u64;
        q[8] = saved.unwrap_or(0);
        q[9] = self.source.now();
        let expiry = d.earliest_timing_expiry();
        q[10] = expiry.is_some() as u64;
        q[11] = expiry.unwrap_or(0);
        let present = crate::clock_bridge::gv_clock_poll_by(&mut q).unwrap();
        if !same && q[6] != 0 {
            *observer = Rc::downgrade(&self.poll_deadline)
        }
        self.poll_deadline.set((q[7] != 0).then_some(q[8]));
        (present == 1).then_some(q[12])
    }

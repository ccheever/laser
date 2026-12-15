fn trace_verdict(v: &Verdict) -> u64 {
    match v {
        Verdict::Idle => 0,
        Verdict::Accepted => 1,
        Verdict::Dropped => 2,
        Verdict::WrongSession | Verdict::StaleGeneration | Verdict::OwnerGone => 3,
        Verdict::Queued => 4,
        _ => 5,
    }
}
impl Session {
    pub fn next_deadline(&mut self) -> Option<ScheduledDeadline> {
        let mut sample = 0;
        let result = self.original_next(&mut sample);
        let mut args = vec![self.deadline.live_installed as u64, sample];
        let mut want = Vec::new();
        if let (Some(a), Some(d)) = (&self.deadline.arm, result) {
            args.extend([a.owner, a.time.now_ms.to_bits(), a.time.at_ms.to_bits()]);
            want.extend([d.at_ms.to_bits(), d.delay_ms.to_bits(), d.token]);
        }
        crate::ah_trace::emit(
            30,
            &crate::ah_trace::words(&args),
            &crate::ah_trace::words(&want),
        );
        result
    }
    pub fn wake_deadline(&mut self, token: u64, now: u64) -> WakeOutcome {
        let mut events = vec![self.deadline.live_installed as u64, token, now];
        if let Some(a) = &self.deadline.arm {
            events.extend([1, a.owner, a.time.now_ms.to_bits(), a.time.at_ms.to_bits()]);
        } else {
            events.extend([0; 4]);
        }
        let mut target = 0;
        let result = self.original_wake(token, now, &mut events, &mut target);
        let code = match result {
            WakeOutcome::Ignored => 0,
            WakeOutcome::Ran => 8,
            WakeOutcome::Refused => 9,
        };
        let want = [code, self.deadline.arm.is_some() as u64, target];
        crate::ah_trace::emit(
            31,
            &crate::ah_trace::words(&events),
            &crate::ah_trace::words(&want),
        );
        result
    }
}

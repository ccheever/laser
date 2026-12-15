    fn armed_deadline(&mut self) -> Option<ArmedDeadline> {
        match ce_bindings::ce_direct_call(4, 0, cfg!(not(exact_core_no_std)), false).unwrap() {
            #[cfg(not(exact_core_no_std))]
            8 => self.capture_arm(),
            9 => None,
            other => panic!("bad arm request {other}"),
        }
    }

    fn post_deadline(&mut self, arm: ArmedDeadline, now_ms: f64) -> Verdict {
        match ce_bindings::ce_direct_call(5, 0, cfg!(not(exact_core_no_std)), false).unwrap() {
            #[cfg(not(exact_core_no_std))]
            10 => self.queue_deadline(arm, now_ms),
            11 => {
                let _ = (arm, now_ms);
                Verdict::AppRefused
            }
            other => panic!("bad deadline request {other}"),
        }
    }

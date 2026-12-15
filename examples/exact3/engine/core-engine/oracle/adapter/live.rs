    fn live_clock(&mut self, clock: Box<dyn FnMut() -> f64>) -> Verdict {
        match ce_bindings::ce_install_clock(self.retired, cfg!(not(exact_core_no_std))).unwrap() {
            0 => Verdict::Ended,
            #[cfg(not(exact_core_no_std))]
            1 => self.lend_clock(clock),
            #[cfg(exact_core_no_std)]
            2 => {
                self.timing.clock = Some(clock);
                Verdict::Accepted
            }
            other => panic!("invalid clock action {other}"),
        }
    }

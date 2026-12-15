    fn resize(&mut self, viewport: Viewport) -> Verdict {
        let mut step = 0;
        let mut result = None;
        loop {
            step = ce_bindings::ce_direct_call(
                2, step, cfg!(not(exact_core_no_std)), result == Some(Verdict::Idle),
            ).unwrap();
            match step {
                4 => result = Some(self.resize_viewport::<false>(viewport, None)),
                5 => return Verdict::Accepted,
                6 => return result.unwrap(),
                other => panic!("bad resize request {other}"),
            }
        }
    }

    #[cfg(not(exact_core_no_std))]
    fn resize_recorded(&mut self, vp: Viewport, at: Option<Arrival>) -> (Verdict, Option<Arrival>) {
        match ce_bindings::ce_direct_call(3, 0, true, false).unwrap() {
            7 => self.resize_recorded_viewport(vp, at),
            other => panic!("bad recorded resize request {other}"),
        }
    }

impl HybridGestureSession {
    fn drive_frame(
        &mut self,
        mode: u32,
        t: f64,
        node: u64,
        transition: Option<Transition>,
        change: Option<Change>,
    ) -> bool {
        let mut tr = transition;
        let mut observation = change;
        let mut op = k::ah_motion_begin(mode).unwrap();
        loop {
            let ok = match op {
                0 => return false,
                1 => self.engine.advance(t).is_ok(),
                2 => self
                    .engine
                    .set_transitions(node, Transitions(vec![tr.take().unwrap()]))
                    .is_ok(),
                3 => self.engine.observe(observation.take().unwrap()).is_ok(),
                4 => {
                    let _ = self.engine.frame();
                    true
                }
                5 => return true,
                _ => unreachable!(),
            };
            op = k::ah_motion_complete(mode, op, ok).unwrap();
        }
    }
}

    pub fn take_layout_retirement(&mut self) -> Option<LayoutRetirement> {
        let mut step = 0;
        let mut open = None;
        loop {
            step = ce_bindings::ce_layout_take(
                step, self.session.is_some(), self.closed.is_some(), open.is_some(),
            ).unwrap();
            match step {
                1 => open = self.session.as_mut().unwrap().take_layout_retirement(),
                2 => return open,
                3 => return self.closed.take(),
                4 => return after(self.closed.take(), open),
                other => panic!("bad layout retirement request {other}"),
            }
        }
    }

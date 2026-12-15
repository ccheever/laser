    fn retire_step(&mut self) -> bool {
        let mut prior = 0;
        let mut ready = false;
        loop {
            prior = ce_bindings::ce_retire_step(
                prior, self.session.is_some(), self.closed.is_some(), ready
            ).unwrap();
            match prior {
                1 => self.retired = true,
                2 => {
                    let retired = self.take_layout_retirement();
                    self.session = None;
                    self.closed = retired;
                }
                3 => ready = self.closed.as_mut().unwrap()(),
                4 => self.closed = None,
                5 => return true,
                6 => return false,
                other => panic!("bad retirement action {other}"),
            }
        }
    }

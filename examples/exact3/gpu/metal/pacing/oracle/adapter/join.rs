    pub fn detached(&mut self) -> Option<Result<(), String>> {
        let mut report = None;
        let mut read = false;
        let mut finished = None;
        loop {
            match gm_detach::gm_pacing_join(
                self.outcome.is_some(), read, report.is_some(),
                finished.is_some(), finished.unwrap_or(false),
            ).unwrap() {
                0 => return None,
                1 => return self.outcome.clone(),
                2 => {
                    report = self.shared.slot().detached.clone();
                    read = true;
                }
                3 => finished = Some(self.link.finished()),
                4 => self.outcome = Some(self.link.join().and(report.take().unwrap())),
                5 => self.outcome = Some(self.link.join().and(Err(
                    "the Metal pacing thread ended without detaching its link".into(),
                ))),
                _ => unreachable!(),
            }
        }
    }

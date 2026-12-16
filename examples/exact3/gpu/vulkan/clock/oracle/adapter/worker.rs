    pub fn new(
        control: T,
        handle: JoinHandle<()>,
        opened: mpsc::Receiver<Result<(), String>>,
    ) -> Self {
        let mut q = [0; 4];
        assert_eq!(clock_bridge::gv_clock_worker(&mut q).unwrap(), 0);
        Self {
            control,
            opened,
            q,
            joining: ThreadJoin::new(handle),
        }
    }
    fn step(&mut self, event: u64, reply: u64) -> u32 {
        self.q[2] = event;
        self.q[3] = reply;
        clock_bridge::gv_clock_worker(&mut self.q).unwrap()
    }
    pub fn ready(&mut self) -> Result<bool, String> {
        let mut error = None;
        let input = match self.opened.try_recv() {
            Ok(Ok(())) => 1,
            Ok(Err(e)) => {
                error = Some(e);
                2
            }
            Err(mpsc::TryRecvError::Empty) => 0,
            Err(mpsc::TryRecvError::Disconnected) => 3,
        };
        match self.step(1, input) {
            0 => Ok(true),
            1 => Ok(false),
            2 => Err(error.unwrap()),
            5 => Err("Android pacing thread ended at startup; fix: retry updates".into()),
            _ => unreachable!(),
        }
    }
    pub fn stop(&mut self) {
        if self.step(2, 0) == 6 {
            self.control.stop()
        }
    }
    pub fn close(slot: &mut Option<Self>, until: Instant) -> Result<bool, String> {
        let Some(worker) = slot else {
            let mut q = [0, 0, 3, 0];
            return Ok(clock_bridge::gv_clock_worker(&mut q).unwrap() == 0);
        };
        let mut action = worker.step(3, 0);
        let mut error = None;
        loop {
            action = match action {
                6 => {
                    worker.control.stop();
                    worker.step(3, 0)
                }
                7 => {
                    let result = match worker.joining.collect(Some(until), Some(thread::current()))
                    {
                        Ok(None) => 0,
                        Ok(Some(Ok(()))) => 1,
                        Ok(Some(Err(_))) => 3,
                        Err(e) => {
                            error = Some(e);
                            2
                        }
                    };
                    worker.step(4, result)
                }
                1 => return Ok(false),
                8 => {
                    return Err(format!(
                        "Android pacing join failed ({}); fix: retry source shutdown",
                        error.unwrap()
                    ));
                }
                0 | 9 => {
                    *slot = None;
                    return if action == 0 {
                        Ok(true)
                    } else {
                        Err("Android pacing thread did not close normally; fix: open a new executor".into())
                    };
                }
                _ => unreachable!(),
            }
        }
    }
}

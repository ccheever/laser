    pub fn new(
        control: T,
        handle: JoinHandle<()>,
        opened: mpsc::Receiver<Result<(), String>>,
    ) -> Self {
        Self {
            control,
            opened,
            task: crate::clock_task::Task::new(),
            joining: ThreadJoin::new(handle),
        }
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
        match self.task.step(1, input) {
            0 => Ok(true),
            1 => Ok(false),
            2 => Err(error.unwrap()),
            5 => Err(crate::clock_task::message(5,"")),
            _ => unreachable!(),
        }
    }
    pub fn stop(&mut self) {
        if self.task.step(2, 0) == 6 {
            self.control.stop()
        }
    }
    pub fn close(slot: &mut Option<Self>, until: Instant) -> Result<bool, String> {
        let Some(worker) = slot else {
            let mut q = [0, 0, 3, 0];
            return Ok(clock_bridge::gv_clock_worker(&mut q).unwrap() == 0);
        };
        let mut action = worker.task.step(3, 0);
        let mut error = None;
        loop {
            action = match action {
                6 => {
                    worker.control.stop();
                    worker.task.step(3, 0)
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
                    worker.task.step(4, result)
                }
                1 => return Ok(false),
                8 => {
                    return Err(crate::clock_task::message(8, &error.unwrap().to_string()));
                }
                0 | 9 => {
                    *slot = None;
                    return if action == 0 {
                        Ok(true)
                    } else {
                        Err(crate::clock_task::message(9,""))
                    };
                }
                _ => unreachable!(),
            }
        }
    }
}

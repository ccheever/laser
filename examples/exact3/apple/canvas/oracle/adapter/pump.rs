    fn pump(&mut self, engine: &mut Interim) -> Result<(), String> {
        let mut job = [0;5];
        let mut status = 0;
        let mut count = 0;
        let mut ids = Vec::new();
        let mut received = None;
        let mut draws = Vec::new().into_iter();
        let mut stopped = None;
        let mut error = None;
        loop {
            match self.state.get_mut().pump(0,status,count,&ids,&mut job).unwrap() {
                0 => return Ok(()),
                1 => {}
                -1 => return Err(error.unwrap()),
                _ => return Err("canvas worker loan refused".into()),
            }
            status = 0;
            count = 0;
            ids.clear();
            #[cfg(exact_canvas_measure)]
            if job[0]==500 || job[0]==506 { self.charge(job[4] as u32,1); }
            match job[0] {
                500 => {
                    let (capability,reply) = received.take().unwrap();
                    engine.deliver(&capability,reply);
                }
                501 => {
                    received = self.replies.try_recv().ok();
                    status = i32::from(received.is_some());
                }
                502 => {
                    ids = engine.take_draw_retirements();
                    if ids.len()>i32::MAX as usize {
                        for part in ids.chunks(i32::MAX as usize) {
                            assert!(self.state.get_mut().extend(0,part).unwrap());
                        }
                        ids.clear();
                    }
                }
                503 => status = match self.worker.post(DrawWork::Retire(job[4])) {
                    Ok(()) => 0,
                    Err(TrySendError::Full(_)) => 1,
                    Err(TrySendError::Disconnected(_)) => -1,
                },
                504 => engine.draw_queue_room(self.worker.room()),
                505 => match engine.take_draws() {
                    Ok(batch) => {
                        count = batch.len() as u64;
                        draws = batch.into_iter();
                    }
                    Err(e) => { error = Some(e); status = -1; }
                },
                506 => match self.worker.post(DrawWork::Draw(draws.next().unwrap())) {
                    Ok(()) => {}
                    Err(TrySendError::Full(_)) => status = 1,
                    Err(TrySendError::Disconnected(DrawWork::Draw(request))) => {
                        stopped = Some(request);
                        status = -1;
                    }
                    Err(TrySendError::Disconnected(_)) => unreachable!(),
                },
                507 => { engine.deliver(&stopped.take().unwrap().capability,
                    Reply::Drawn(Err(DrawFailure::Unavailable(canvas_message(8,0,""))))); }
                _ => unreachable!(),
            }
        }
    }

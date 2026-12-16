    fn drive(&mut self, mode: u64, until: Option<Instant>) -> Result<Option<Duration>, String> {
        let origin = Instant::now();
        let ns = |i: Instant| i.saturating_duration_since(origin).as_nanos() as u64;
        let instant = |x| origin + Duration::from_nanos(x);
        let mut q = [0; 16];
        (q[0], q[1]) = match self.source_state {
            SourceState::Closed => (0, 0),
            SourceState::Starting(d) => (1, ns(d)),
            SourceState::Retiring(d) => (2, ns(d)),
            SourceState::Running => (3, 0),
        };
        q[2] = self.sink.0.lock().unwrap().terminal as u64;
        q[3] = mode;
        q[4] = until.is_some() as u64;
        q[5] = until.map_or(0, ns);
        q[7] = self.generation as u64;
        q[8] = self.ticket;
        let mut err = None;
        loop {
            q[6] = ns(Instant::now());
            let cmd = clock_bridge::gv_source_step(&mut q).unwrap();
            self.ticket = q[8];
            self.source_state = match q[0] {
                0 => SourceState::Closed,
                1 => SourceState::Starting(instant(q[1])),
                2 => SourceState::Retiring(instant(q[1])),
                3 => SourceState::Running,
                _ => unreachable!(),
            };
            let reply = match cmd {
                0 => return Ok(None),
                1 => return Ok(Some(Duration::from_nanos(q[15]))),
                2 => return Err(err.unwrap()),
                5 => return Err(STARTUP_TIMEOUT.into()),
                6 => return Err(SHUTDOWN_TIMEOUT.into()),
                2305 => {
                    self.sink.0.lock().unwrap().terminal = false;
                    self.source.start(self.sink.clone()).map(|_| true)
                }
                2306 => self.source.ready(),
                2307 => {
                    self.sink.0.lock().unwrap().retire();
                    self.source.stop();
                    Ok(true)
                }
                2308 => self.source.end(instant(q[15])),
                2309 => {
                    let mut s = self.sink.0.lock().unwrap();
                    s.last_display = 0;
                    s.enabled_at = self.source.now();
                    s.thread = Some(thread::current());
                    drop(s);
                    self.source.resume();
                    Ok(true)
                }
                _ => panic!("bad source action {cmd}"),
            };
            q[10] = q[7];
            q[11] = q[8];
            q[12] = match reply {
                Ok(ready) => ready as u64,
                Err(e) => {
                    err = Some(e);
                    2
                }
            };
        }
    }
    fn advance_source(&mut self, until: Option<Instant>) -> Result<Option<Duration>, String> {
        self.drive(0, until)
    }
    fn retire_source(&mut self) {
        self.drive(2, None).unwrap();
    }
    fn stop_source(&mut self, until: Instant) -> Result<(), String> {
        self.drive(1, Some(until)).map(|_| ())
    }
    fn set_rate_cap(&mut self, hz: NonZeroU32) {
        let resume =
            self.sink
                .0
                .lock()
                .unwrap()
                .send([9, hz.get() as u64, self.source.now(), 0, 0, 0]);
        if resume {
            self.source.resume()
        }
    }
}

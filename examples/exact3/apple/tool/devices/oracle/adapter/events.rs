impl Events {
    fn from_stream(child: Child, lines: Receiver<String>) -> Self {
        let mut stream = [0; 18];
        assert!(device_ffi::at_devices_stream_open(&mut stream, 1, 0, 1).unwrap());
        Self {
            child,
            lines,
            stream,
        }
    }

    fn receiver(&self) -> &Receiver<String> {
        assert_eq!(device_ffi::at_devices_receiver(&self.stream, 1).unwrap(), 1);
        &self.lines
    }

    pub fn next(&self, until: Instant, waiting_for: &str) -> Result<Seen> {
        let epoch = Instant::now().min(until);
        loop {
            let remaining = device_ffi::at_events_remaining(
                (until - epoch).as_nanos().try_into().unwrap(),
                epoch.elapsed().as_nanos().try_into().unwrap(),
            )
            .unwrap();
            let msg = self
                .receiver()
                .recv_timeout(Duration::from_nanos(remaining));
            let line = msg.as_deref().unwrap_or_default();
            let mut d = vec![0; line.len() + waiting_for.len() + 256];
            let mut pid = [0];
            let code = device_ffi::at_events_next(
                line.as_bytes(),
                waiting_for.as_bytes(),
                msg.is_ok(),
                &mut pid,
                &mut d,
            )
            .unwrap();
            d.truncate(code as u32 as usize);
            match code >> 32 {
                0 => return Ok(Seen::App(native_value(&d)?, pid[0])),
                1 => return Ok(Seen::Refusal(String::from_utf8(d).unwrap())),
                2 => return Ok(Seen::SystemAlert(String::from_utf8(d).unwrap())),
                3 => continue,
                4 => return Err(String::from_utf8(d).unwrap().into()),
                _ => return Err("event storage refused".into()),
            }
        }
    }
}

impl Drop for Events {
    fn drop(&mut self) {
        let job = &mut self.stream;
        let mut done = Vec::new();
        loop {
            let slot = device_ffi::at_devices_stream_close(job, &done, 1).unwrap();
            if job[8] != 0 {
                assert_eq!(slot, 1);
                break;
            }
            assert_eq!(slot, 0);
            let result = match job[3] {
                23 => self.child.kill(),
                22 => self.child.wait().map(drop),
                _ => unreachable!(),
            };
            done = job[9..13].to_vec();
            done.resize(8, 0);
            done[5] = result.is_err().into();
        }
    }
}

impl Events {
    pub fn next(&self, until: Instant, waiting_for: &str) -> Result<Seen> {
        let epoch = Instant::now().min(until);
        loop {
            let remaining = device_ffi::at_events_remaining(
                (until - epoch).as_nanos().try_into().unwrap(),
                epoch.elapsed().as_nanos().try_into().unwrap(),
            )
            .unwrap();
            let msg = self.lines.recv_timeout(Duration::from_nanos(remaining));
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
                0 => return Ok(Seen::App(serde_json::from_slice(&d).unwrap(), pid[0])),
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
        let mut job = [0; 17];
        job[0] = 1;
        job[12] = self.child.id().into();
        let mut done = Vec::new();
        while device_ffi::at_events_close(&mut job, &done) == Ok(0) && job[8] == 0 {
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

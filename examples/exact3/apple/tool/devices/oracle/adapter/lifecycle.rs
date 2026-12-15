pub fn dispose(id: &str) -> Result<()> {
    let mut job = [0; 27];
    job[17] = 1;
    job[18] = 1;
    let mut done = Vec::new();
    let mut shutdown = None;
    let mut deletion = None;
    loop {
        assert_eq!(device_ffi::at_dispose(&mut job, &done).unwrap(), 0);
        if job[8] != 0 {
            if job[4] == 0 {
                return Ok(());
            }
            let e = deletion.unwrap();
            return Err(if let Some(s) = shutdown {
                format!("{s}; {e}").into()
            } else {
                e
            });
        }
        done = job[9..13].to_vec();
        done.resize(8, 0);
        let (verb, slot) = match job[2] {
            6 => ("shutdown", &mut shutdown),
            7 => ("delete", &mut deletion),
            _ => unreachable!(),
        };
        *slot = simctl(&[verb, id]).err();
        done[5] = slot.is_some().into();
    }
}

impl Simulator {
    pub fn create() -> Result<Self> {
        let mut d = [0; 32];
        let n = device_ffi::at_simulator_create(std::process::id(), &mut d).unwrap();
        Self::named(std::str::from_utf8(&d[..n as usize]).unwrap())
    }

    pub fn named(session: &str) -> Result<Self> {
        let mut s = Self::unbooted(session, true)?;
        let mut job = [0; 27];
        assert_eq!(
            device_ffi::at_simulator_named(&mut job, (!s.id.is_empty()).into()).unwrap(),
            0
        );
        s.drive(job, false)?;
        Ok(s)
    }

    pub fn fresh_named(session: &str) -> Result<Self> {
        let mut s = Self::unbooted(session, false)?;
        let mut job = [0; 27];
        assert_eq!(device_ffi::at_simulator_fresh_named(&mut job).unwrap(), 0);
        s.drive(job, true)?;
        Ok(s)
    }

    pub fn named_for_automation(session: &str) -> Result<Self> {
        let mut s = Self::unbooted(session, true)?;
        let mut job = [0; 27];
        assert_eq!(
            device_ffi::at_simulator_named_for_automation(&mut job, (!s.id.is_empty()).into())
                .unwrap(),
            0
        );
        s.drive(job, false)?;
        Ok(s)
    }

    fn live_job(&self) -> [u64; 27] {
        let mut job = [0; 27];
        job[17] = self.owns_device.into();
        job[18] = (!self.id.is_empty()).into();
        job[24] = self.pids.len() as u64;
        job
    }

    pub fn restart(&mut self) -> Result<()> {
        let mut job = self.live_job();
        job[22] = self
            .bundles
            .get_mut()
            .unwrap_or_else(|e| e.into_inner())
            .len() as u64;
        assert_eq!(device_ffi::at_simulator_restart(&mut job).unwrap(), 0);
        self.drive(job, false)
    }

    pub fn delete(&mut self) -> Result<()> {
        let mut job = self.live_job();
        assert_eq!(device_ffi::at_simulator_delete(&mut job).unwrap(), 0);
        self.drive(job, false)
    }

    fn drive(&mut self, mut job: [u64; 27], announce: bool) -> Result<()> {
        let start = Instant::now();
        let mut errors: Vec<Option<Failure>> = vec![];
        let mut shutdown = None;
        let mut timeout = None;
        while job[8] == 0 {
            let mut done = [0; 8];
            done[..4].copy_from_slice(&job[9..13]);
            let mut answer = String::new();
            let result = match job[2] {
                1 => simctl(&["create", &self.name, self.pin.device_type, self.pin.runtime]).map(
                    |id| {
                        self.id = id;
                        done[6] = (!self.id.is_empty()).into();
                        if announce {
                            eprintln!("created {} ({})", self.name, self.id);
                        }
                    },
                ),
                2 => simctl(&["boot", &self.id]).map(drop),
                3 => simctl_with_limit(
                    &["bootstatus", &self.id, "-b"],
                    Duration::from_secs(job[15]),
                )
                .map(drop),
                4 => simctl(&[
                    "spawn",
                    &self.id,
                    "launchctl",
                    "print",
                    "system/com.apple.SpringBoard",
                ])
                .map(|s| answer = s),
                5 => Ok(std::thread::sleep(Duration::from_nanos(job[15]))),
                6 | 10 => simctl(&["shutdown", &self.id]).map(drop),
                7 => simctl(&["delete", &self.id]).map(|_| {
                    eprintln!("deleted {} ({})", self.name, self.id);
                    self.id.clear();
                }),
                8 => self
                    .bundles
                    .get_mut()
                    .map_err(|_| Failure::from("simulator bundle list was interrupted"))
                    .map(|paths| paths[job[13] as usize].clone())
                    .and_then(|path| self.install_bundle(&path)),
                9 => crate::terminate(self.pids[job[13] as usize]),
                _ => unreachable!(),
            };
            if job[2] == 4 {
                timeout = Some(Failure::environment(format!(
                    "SpringBoard did not start on {}; inspect CoreSimulator: {:?}",
                    self.id,
                    result.as_ref().err()
                )));
            }
            if job[2] == 6 {
                shutdown = result.as_ref().err().map(ToString::to_string);
            }
            if let Err(mut e) = result {
                if job[2] == 7 {
                    if let Some(s) = shutdown.take() {
                        e = format!("{s}; {e}").into();
                    }
                }
                done[5] = 4 + errors.len() as u64;
                errors.push(Some(e));
            }
            let now = start.elapsed().as_nanos().try_into().unwrap();
            assert_eq!(
                device_ffi::at_simulator_step(&mut job, &done, answer.as_bytes(), now).unwrap(),
                0
            );
            self.owns_device = job[17] != 0;
            if job[24] == 0 {
                self.pids.clear();
            }
        }
        let error = match job[4] {
            0 => return Ok(()),
            1 => return Err("restart needs a simulator this check created".into()),
            3 => timeout.unwrap(),
            n => errors[n as usize - 4].take().unwrap(),
        };
        if job[26] >= 4 && job[26] != job[4] && !announce && job[20] != 1 {
            let cleanup = errors[job[26] as usize - 4].take().unwrap();
            return Err(format!("{error}; cleanup failed: {cleanup}").into());
        }
        Err(error)
    }
}

impl Drop for Simulator {
    fn drop(&mut self) {
        let _ = self.delete();
    }
}

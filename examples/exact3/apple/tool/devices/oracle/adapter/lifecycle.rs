fn operation(op: u64, id: &str, name: &str) -> (Vec<u8>, u32) {
    let mut d = vec![0; id.len() + name.len() + 256];
    let n = device_ffi::at_devices_session_operation(op, id.as_bytes(), name.as_bytes(), &mut d)
        .unwrap();
    (d, n)
}

pub fn dispose(id: &str) -> Result<()> {
    let mut job = [0; 27];
    job[17] = 1;
    job[18] = 1;
    let mut done = Vec::new();
    let mut shutdown: Option<Failure> = None;
    let mut deletion: Option<Failure> = None;
    loop {
        assert_eq!(device_ffi::at_dispose(&mut job, &done).unwrap(), 0);
        if job[8] != 0 {
            if job[4] == 0 {
                return Ok(());
            }
            let e = deletion.unwrap();
            return Err(if let Some(s) = shutdown {
                message(9, &[&s.to_string(), &e.to_string()]).into()
            } else {
                e
            });
        }
        done = job[9..13].to_vec();
        done.resize(8, 0);
        let slot = match job[2] {
            6 => &mut shutdown,
            7 => &mut deletion,
            _ => unreachable!(),
        };
        let (buf, n) = operation(job[2], id, "");
        *slot = simctl(&command_args(&buf, n)?).err();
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
        let mut job = s.live_job();
        let borrowed = s.owner[4];
        assert_eq!(
            device_ffi::at_simulator_named(&mut job, borrowed).unwrap(),
            0
        );
        s.drive(job, false)?;
        Ok(s)
    }

    pub fn fresh_named(session: &str) -> Result<Self> {
        let mut s = Self::unbooted(session, false)?;
        let mut job = s.live_job();
        assert_eq!(device_ffi::at_simulator_fresh_named(&mut job).unwrap(), 0);
        s.drive(job, true)?;
        Ok(s)
    }

    pub fn named_for_automation(session: &str) -> Result<Self> {
        let mut s = Self::unbooted(session, true)?;
        let mut job = s.live_job();
        let borrowed = s.owner[4];
        assert_eq!(
            device_ffi::at_simulator_named_for_automation(&mut job, borrowed).unwrap(),
            0
        );
        s.drive(job, false)?;
        Ok(s)
    }

    fn live_job(&mut self) -> [u64; 27] {
        let mut job = [0; 27];
        let store = self.bundles.get_mut().unwrap_or_else(|e| e.into_inner());
        let count = device_ffi::at_simulator_stored(store, u32::MAX).unwrap();
        assert!(device_ffi::at_devices_lend(
            &mut self.owner,
            &mut job,
            1,
            (!self.id.is_empty()).into(),
            self.pids.len().try_into().unwrap(),
            count.try_into().unwrap()
        )
        .unwrap());
        job
    }

    pub fn restart(&mut self) -> Result<()> {
        let mut job = self.live_job();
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
            let (buf, n) = operation(job[2], &self.id, &self.name);
            let args = if n == 0 {
                vec![]
            } else {
                command_args(&buf, n)?
            };
            let result = match job[2] {
                1 => simctl(&args).map(|id| {
                    self.id = id;
                    done[6] = (!self.id.is_empty()).into();
                    if announce {
                        eprintln!("{}", message(19, &[&self.name, &self.id]));
                    }
                }),
                2 => simctl(&args).map(drop),
                3 => simctl_with_limit(&args, Duration::from_secs(job[15])).map(drop),
                4 => simctl(&args).map(|s| answer = s),
                5 => Ok(std::thread::sleep(Duration::from_nanos(job[15]))),
                6 | 10 => simctl(&args).map(drop),
                7 => simctl(&args).map(|_| {
                    eprintln!("{}", message(20, &[&self.name, &self.id]));
                    self.id.clear();
                }),
                8 => self
                    .bundles
                    .get_mut()
                    .map_err(|_| Failure::from("simulator bundle list was interrupted"))
                    .map(|store| {
                        let r = device_ffi::at_simulator_stored(store, job[13].try_into().unwrap())
                            .unwrap();
                        let start = (r >> 32) as usize;
                        PathBuf::from(
                            std::str::from_utf8(&store[start..start + r as u32 as usize]).unwrap(),
                        )
                    })
                    .and_then(|path| self.install_bundle(&path)),
                9 => crate::terminate(self.pids[job[13] as usize]),
                _ => unreachable!(),
            };
            if job[2] == 4 {
                timeout = Some(Failure::environment(message(
                    11,
                    &[&self.id, &format!("{:?}", result.as_ref().err())],
                )));
            }
            if job[2] == 6 {
                shutdown = result.as_ref().err().map(ToString::to_string);
            }
            if let Err(mut e) = result {
                if job[2] == 7 {
                    if let Some(s) = shutdown.take() {
                        e = message(9, &[&s.to_string(), &e.to_string()]).into();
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

            if job[24] == 0 {
                self.pids.clear();
            }
        }
        assert!(device_ffi::at_devices_commit(&mut self.owner, &job, 1).unwrap());
        let error = match job[4] {
            0 => return Ok(()),
            1 => return Err("restart needs a simulator this check created".into()),
            3 => timeout.unwrap(),
            n => errors[n as usize - 4].take().unwrap(),
        };
        if job[26] >= 4 && job[26] != job[4] && !announce && job[20] != 1 {
            let cleanup = errors[job[26] as usize - 4].take().unwrap();
            return Err(message(10, &[&error.to_string(), &cleanup.to_string()]).into());
        }
        Err(error)
    }
}

impl Drop for Simulator {
    fn drop(&mut self) {
        let _ = self.delete();
    }
}

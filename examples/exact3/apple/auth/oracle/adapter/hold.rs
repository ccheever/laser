fn open_file(path: &Path, mode: u32) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(mode)
        .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(path)
}
fn probe<T>(reply: Result<T, i32>) -> u32 {
    k::aa_probe(reply.is_ok(), reply.err().unwrap_or_default()).unwrap()
}

impl<S: SecOps> KeychainBackend<S> {
    fn hold(&self, wait: bool, flight: Option<&str>) -> Result<(File, (u64, u64)), SecretError> {
        let deadline = Instant::now() + Duration::from_nanos(k::aa_deadline(wait).unwrap());
        let path = match flight {
            None => self.lease.clone(),
            Some(name) => {
                check_record_room(name)?;
                if k::sec_name(name.as_bytes(), false).unwrap() != 0 {
                    return Err(error(26, text(6, name, "")));
                }
                self.flight_path(name)
            }
        };
        let mut anchor: Option<File> = None;
        let mut file: Option<File> = None;
        let mut state = [0; 8];
        let mut phase = 0;
        let mut response = 0;
        let (mut dev, mut ino, mut remaining) = (0, 0, 0);
        let mut failure = None;
        loop {
            phase = k::aa_hold(
                flight.is_some(),
                phase,
                response,
                dev,
                ino,
                remaining,
                &mut state,
            )
            .unwrap();
            response = 0;
            let result = match phase {
                1 => fs::DirBuilder::new()
                    .recursive(true)
                    .mode(u32::try_from(state[6]).expect("K request field exceeds u32"))
                    .create(self.parent()),
                2 => fs::DirBuilder::new()
                    .mode(u32::try_from(state[6]).expect("K request field exceeds u32"))
                    .create(&path),
                3 => {
                    let opened = match flight {
                        Some(_) => open_file(
                            &path,
                            u32::try_from(state[7]).expect("K request field exceeds u32"),
                        ),
                        None => OpenOptions::new()
                            .read(true)
                            .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
                            .open(&path),
                    };
                    opened.map(|f| anchor = Some(f))
                }
                4 => protect(anchor.as_ref().unwrap()),
                5 => match anchor.as_ref().unwrap().try_lock() {
                    Ok(()) => Ok(()),
                    Err(TryLockError::WouldBlock) => {
                        response = 4;
                        remaining = deadline
                            .saturating_duration_since(Instant::now())
                            .as_nanos()
                            .try_into()
                            .expect("remaining time is bounded by the u64 deadline");
                        continue;
                    }
                    Err(TryLockError::Error(e)) => Err(e),
                },
                6 | 7 => {
                    let (valid, d, i) = id(if phase == 6 {
                        anchor.as_ref().unwrap().metadata()
                    } else {
                        fs::symlink_metadata(&path)
                    });
                    (dev, ino) = (d, i);
                    response = u32::from(!valid);
                    continue;
                }
                8 => open_file(
                    &path.join(text(20, "", "")),
                    u32::try_from(state[7]).expect("K request field exceeds u32"),
                )
                .map(|f| file = Some(f)),
                9 => protect(file.as_ref().unwrap()),
                10 => {
                    drop(file.take());
                    continue;
                }
                11 => {
                    state[5] = self.marked.load(Ordering::Relaxed) as u64;
                    continue;
                }
                12 | 13 | 16 | 17 => {
                    let key = text(if phase == 17 { 22 } else { 21 }, "", "");
                    let item = Item {
                        service: &self.credentials,
                        account: &key,
                    };
                    response = if phase == 13 {
                        probe(self.ops.add(item, text(23, "", "").as_bytes()))
                    } else {
                        probe(self.ops.copy(item))
                    };
                    continue;
                }
                14 => {
                    self.marked.store(state[5] != 0, Ordering::Relaxed);
                    continue;
                }
                15 => {
                    std::thread::sleep(Duration::from_nanos(state[3]));
                    continue;
                }
                18 => {
                    drop(anchor.take());
                    continue;
                }
                100 => return Ok((anchor.take().unwrap(), (state[1], state[2]))),
                101 => return Err(SecretError::Busy),
                102..=104 => {
                    let detail = failure
                        .map(|e: io::Error| e.to_string())
                        .unwrap_or_default();
                    return Err(error(
                        phase,
                        text(
                            u32::try_from(state[4]).expect("K request field exceeds u32"),
                            &detail,
                            "",
                        ),
                    ));
                }
                _ => unreachable!("{phase}"),
            };
            if let Err(e) = result {
                response = match e.kind() {
                    ErrorKind::AlreadyExists => 3,
                    ErrorKind::PermissionDenied => 2,
                    _ => 1,
                };
                failure = Some(e)
            }
        }
    }
    fn guard(&self, wait: bool) -> Result<Lease<'_, S>, SecretError> {
        let (_anchor, identity) = self.hold(wait, None)?;
        Ok(Lease {
            store: self,
            _anchor,
            identity,
        })
    }
}
impl<S: SecOps> LeasedBackend for KeychainBackend<S> {
    fn lease(&self) -> Result<impl CredentialLease + '_, SecretError> {
        self.guard(true)
    }
    fn try_lease(&self) -> Result<impl CredentialLease + '_, SecretError> {
        self.guard(false)
    }
    fn try_flight(&self, name: &str) -> Result<Flight, SecretError> {
        self.hold(false, Some(name)).map(|(f, _)| Flight::new(f))
    }
}

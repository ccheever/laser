#[inline(always)]
pub(super) fn tally(_path: &Path, _op: Op) {
    #[cfg(any(test, feature = "observe"))]
    WORK.with(|w| {
        use std::os::unix::ffi::OsStrExt;
        let mut work = w.get();
        let parent = _path.parent().and_then(Path::file_name).unwrap_or_default();
        let leaf = _path.file_name().unwrap_or_default();
        let class = fh_k::fh_name_class(leaf.as_bytes(), parent.as_bytes()).unwrap();
        let (op, bytes) = match _op {
            Op::Open => (0, 0),
            Op::Read(n) => (1, n as u64),
            Op::Length => (2, 0),
            Op::Listing => (3, 0),
            Op::Create => (4, 0),
            Op::Unlink => (5, 0),
        };
        let c = &mut work.by[class as usize];
        let mut v = fh_k::FhCount {
            opens: c.opens,
            reads: c.reads,
            read_bytes: c.read_bytes,
            lengths: c.lengths,
            listings: c.listings,
            creates: c.creates,
            unlinks: c.unlinks,
        };
        assert!(fh_k::fh_tally(&mut v, op, bytes).unwrap());
        *c = Count {
            opens: v.opens,
            reads: v.reads,
            read_bytes: v.read_bytes,
            lengths: v.lengths,
            listings: v.listings,
            creates: v.creates,
            unlinks: v.unlinks,
        };
        w.set(work);
    });
}

impl Names {
    fn as_names(&self) -> fh_k::FhNames {
        fh_k::FhNames {
            stopped: match &self.stopped {
                None => 0,
                Some(FileError::AccessDenied(_)) => 5,
                Some(_) => 4,
            },
            failed: u32::from(self.failed.is_some()),
            armed: self.armed.into(),
            at_limit: self.at_limit.into(),
            made: self.made.len().try_into().unwrap(),
            ..Default::default()
        }
    }

    fn on_error(&mut self, op: u32, e: &io::Error) {
        let mut n = self.as_names();
        let kind = match e.kind() {
            io::ErrorKind::PermissionDenied => 5,
            io::ErrorKind::StorageFull => 3,
            _ => 4,
        };
        let flags = fh_k::fh_names_state(&mut n, op, kind, super::handles::exhausted(e)).unwrap();
        self.fh_latch_payload(&n, flags, e);
    }
    fn fh_latch_payload(&mut self, n: &fh_k::FhNames, flags: u32, e: &io::Error) {
        if flags & 2 != 0 {
            let text = format!(
                "the native writer stopped after a failed file operation ({e}); reopen the store"
            );
            self.stopped = Some(match n.stopped {
                5 => FileError::AccessDenied(text),
                4 => FileError::Host(text),
                _ => unreachable!(),
            });
        }
        if flags & 1 != 0 {
            self.failed = Some((e.kind(), e.to_string()));
        }
    }

    fn latch<T>(&mut self, op: impl FnOnce(&mut Self) -> io::Result<T>) -> io::Result<T> {
        self.check()?;
        let result = op(self);
        if let Err(e) = &result {
            self.on_error(3, e);
        }
        result
    }
    pub fn fail(&mut self, e: &io::Error) {
        self.on_error(2, e)
    }
    pub fn arm(&mut self) {
        let mut n = self.as_names();
        fh_k::fh_names_state(&mut n, 1, 0, false).unwrap();
        self.armed = n.armed != 0;
    }
    pub fn begin(&mut self) -> Result<(), Refusal> {
        let mut n = self.as_names();
        if fh_k::fh_names_state(&mut n, 0, 0, false).unwrap() != 0 {
            return Err(self.stop().unwrap());
        }
        self.armed = n.armed != 0;
        if n.failed == 0 {
            self.failed = None;
        }
        self.made.truncate(n.made as usize);
        Ok(())
    }

    pub fn draw(&mut self) -> io::Result<u128> {
        loop {
            #[cfg(any(test, feature = "observe"))]
            {
                use std::sync::atomic::Ordering::Relaxed;
                if self.draws.load(Relaxed) != 0 {
                    let mut words = [0u64; 2];
                    for word in &mut words {
                        self.draws
                            .try_update(Relaxed, Relaxed, |x| {
                                let mut n = fh_k::FhNames {
                                    draws: x,
                                    ..Default::default()
                                };
                                *word = fh_k::fh_draw_word(&mut n).unwrap();
                                Some(n.draws)
                            })
                            .unwrap();
                    }
                    return Ok(u128::from(words[0]) | (u128::from(words[1]) << 64));
                }
            }
            let x = random_bits()?;
            if fh_k::fh_draw_valid(x as u64, (x >> 64) as u64).unwrap() {
                return Ok(x);
            }
        }
    }
}

impl Names {
    fn drive_publication(
        &mut self,
        op: u32,
        borrowed: Option<&File>,
        from: &Path,
        to: &Path,
        bytes: &[u8],
    ) -> io::Result<()> {
        let input = fh_k::FhIo {
            op,
            handle: u64::from(borrowed.is_some()),
            b: bytes.len() as u64,
            ..Default::default()
        };
        let initial = self.as_names();
        let mut owned = None;
        let mut error = None;
        let mut log = Vec::new();
        loop {
            let mut state = initial;
            let step = fh_k::fh_names_step(&mut state, &input, &log, bytes).unwrap();
            assert_eq!(step.index as usize, log.len() / 6);
            if step.op == 0 {
                if step.flags == 0 {
                    return Ok(());
                }
                if let Some(e) = error {
                    return Err(e);
                }
                self.check()?;
                return Err(io::ErrorKind::InvalidData.into());
            }
            let effect = (|| -> io::Result<u64> {
                match step.op {
                    5 => {
                        if !self.exists(from)? {
                            // Only an actual negative lookup means the stage is absent.
                            return Err(io::Error::from_raw_os_error(2));
                        }
                    }
                    9 => self.unlink(&from.to_owned())?,
                    2 => {
                        owned = Some(self.fresh(from)?);
                        return Ok(2);
                    }
                    3 => drop(owned.take()),
                    13 => {
                        let file = owned.as_ref().unwrap();
                        self.put(
                            file,
                            step.at,
                            &bytes[step.a as usize..(step.a + step.b) as usize],
                        )?;
                        return Ok(step.b);
                    }
                    17 => self.barrier(borrowed.or(owned.as_ref()).unwrap())?,
                    11 => self.rename(&from.to_owned(), &to.to_owned())?,
                    22 => self.directory(fh_parent(to)?)?,
                    other => panic!("invalid publication effect {other}"),
                }
                Ok(0)
            })();
            let (n, errno) = match effect {
                Ok(n) => (n, 0),
                Err(e) => {
                    let code = e.raw_os_error().unwrap_or(match e.kind() {
                        io::ErrorKind::NotFound if step.op != 5 => 2,
                        io::ErrorKind::StorageFull => 28,
                        io::ErrorKind::PermissionDenied => 13,
                        _ => 5,
                    });
                    error = Some(e);
                    (u64::MAX, code as u64)
                }
            };
            log.extend([n, errno, 0, 0, 0, 0]);
        }
    }
    pub fn bytes(&mut self, to: &Path, b: &[u8]) -> io::Result<()> {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};
        let bytes = to.as_os_str().as_bytes();
        let mut stage = vec![0; bytes.len() + 6];
        let len = fh_k::fh_stage_path(bytes, &mut stage).unwrap();
        stage.truncate(len as usize);
        let tmp = PathBuf::from(std::ffi::OsString::from_vec(stage));
        self.drive_publication(100, None, &tmp, to, b)
    }
    pub fn publish(&mut self, file: &File, from: &Path, to: &Path) -> io::Result<()> {
        self.drive_publication(101, Some(file), from, to, &[])
    }
    pub fn name_synced(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        self.drive_publication(102, None, from, to, &[])
    }
}

// One kernel call per K request. FileExt::write_all_at is bypassed.
fn fh_positioned(file: &File, at: u64, bytes: &[u8]) -> io::Result<()> {
    let r = fh_k::FhIo {
        op: 13,
        at,
        b: bytes.len() as u64,
        handle: 1,
        ..Default::default()
    };
    let mut log = Vec::new();
    let mut last = None;
    loop {
        let step = fh_k::fh_write_step(&r, &log, bytes).unwrap();
        assert_eq!(step.index as usize, log.len() / 6);
        match step.op {
            0 if step.flags == 0 => return Ok(()),
            0 if step.flags == 6 => return Err(io::ErrorKind::InvalidInput.into()),
            0 => return Err(last.unwrap_or_else(|| io::ErrorKind::WriteZero.into())),
            13 => {
                let start = step.a as usize;
                let chunk = &bytes[start..start + step.b as usize];
                let (n, errno) = match file.write_at(chunk, step.at) {
                    Ok(n) => {
                        last = None;
                        (n as u64, 0)
                    }
                    Err(e) => {
                        let errno = e.raw_os_error().unwrap_or(5);
                        last = Some(e);
                        (u64::MAX, errno as u64)
                    }
                };
                log.extend([n, errno, 0, 0, 0, 0]);
            }
            _ => unreachable!("bad positioned-write command"),
        }
    }
}

impl Names {
    // The surrounding Volume holds PathBuf values. K chooses the complete
    // new order on a successful create, unlink or rename.
    fn fh_changed(&mut self, op: u32, operands: &[&Path]) {
        use std::os::unix::ffi::OsStrExt;
        let slots: Vec<&Path> = self
            .made
            .iter()
            .map(PathBuf::as_path)
            .chain(operands.iter().copied())
            .collect();
        let mut bytes = Vec::new();
        let mut offsets = vec![0];
        for path in &slots {
            bytes.extend_from_slice(path.as_os_str().as_bytes());
            offsets.push(bytes.len().try_into().unwrap());
        }
        let mut order = vec![0; slots.len()];
        let mut state = self.as_names();
        assert!(fh_k::fh_made(&mut state, op, &bytes, &offsets, &mut order).unwrap());
        self.made = order[..state.made as usize]
            .iter()
            .map(|i| slots[*i as usize].to_owned())
            .collect();
    }
}

#[cfg(any(test, feature = "observe"))]
impl Names {
    fn fh_work(&mut self, op: u32, start: u64, amount: u64) {
        let mut io = fh_k::FhCounters {
            write_calls: self.io.write_calls,
            write_bytes: self.io.write_bytes,
            fill_log_bytes: self.io.fill_log_bytes,
            run_allocations: self.io.run_allocations,
            run_allocated_bytes: self.io.run_allocated_bytes,
            sync_calls: self.io.sync_calls,
            renames: self.io.renames,
            directory_syncs: self.io.directory_syncs,
            unlinks: self.io.unlinks,
            ..Default::default()
        };
        assert!(fh_k::fh_name_account(&mut io, op, start, amount).unwrap());
        self.io.write_calls = io.write_calls;
        self.io.write_bytes = io.write_bytes;
        self.io.fill_log_bytes = io.fill_log_bytes;
        self.io.run_allocations = io.run_allocations;
        self.io.run_allocated_bytes = io.run_allocated_bytes;
        self.io.sync_calls = io.sync_calls;
        self.io.renames = io.renames;
        self.io.directory_syncs = io.directory_syncs;
        self.io.unlinks = io.unlinks;
    }
}

impl Names {
    fn fh_check(&self, op: u32) -> io::Result<()> {
        let mut state = self.as_names();
        match fh_k::fh_names_state(&mut state, op, 0, false).unwrap() {
            0 => Ok(()),
            4 => Err(match self.stopped.as_ref().unwrap() {
                FileError::AccessDenied(text) => {
                    io::Error::new(io::ErrorKind::PermissionDenied, text.clone())
                }
                FileError::Host(text) => io::Error::other(text.clone()),
                FileError::NotFound => io::ErrorKind::NotFound.into(),
                FileError::ShortRead => io::ErrorKind::UnexpectedEof.into(),
                FileError::NoSpace => io::ErrorKind::StorageFull.into(),
            }),
            _ => unreachable!(),
        }
    }

    pub fn check(&self) -> io::Result<()> {
        self.fh_check(5)
    }

    pub(super) fn optionally<T>(
        &mut self,
        op: impl FnOnce(&mut Self) -> io::Result<T>,
    ) -> io::Result<T> {
        self.fh_check(4)?;
        op(self)
    }
}

fn fh_parent(path: &Path) -> io::Result<&Path> {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let raw = path.as_os_str().as_bytes();
    match fh_k::fh_parent_len(raw).unwrap() {
        u32::MAX => Err(io::ErrorKind::InvalidInput.into()),
        n => Ok(Path::new(OsStr::from_bytes(&raw[..n as usize]))),
    }
}

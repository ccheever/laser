// Each reply is issued once. Closed descriptors leave the operation
// immediately. Only a successful exclusive create can transfer a file.
impl Names {
    fn fh_control(
        &mut self,
        op: u32,
        path: Option<&Path>,
        borrowed: Option<&File>,
        len: u64,
    ) -> io::Result<Option<File>> {
        let req = fh_k::FhIo {
            op,
            flags: 2 * u32::from(cfg!(any(test, feature = "powercut-native")))
                + 4 * u32::from(cfg!(test)),
            handle: u64::from(borrowed.is_some()),
            b: len,
            ..Default::default()
        };
        let mut log = Vec::new();
        let mut owned: Option<File> = None;
        let mut error = None;
        loop {
            let r = fh_k::fh_control_step(&req, &log).unwrap();
            assert_eq!(r.index as usize, log.len() / 6);
            if r.op == 0 {
                if r.flags != 0 {
                    assert!(owned.is_none());
                    return Err(error.expect("invalid control history"));
                }
                assert_eq!(r.a, 2 * u64::from(owned.is_some()));
                return Ok(owned);
            }
            let result = (|| -> io::Result<u64> {
                match r.op {
                    2 => {
                        let p = path.unwrap();
                        assert!(owned.is_none());
                        if r.flags == 0 {
                            owned = Some(File::open(p)?);
                        } else {
                            owned = Some(
                                OpenOptions::new()
                                    .read(true)
                                    .write(true)
                                    .create_new(true)
                                    .mode(r.flags)
                                    .open(p)?,
                            );
                            tally(p, Op::Create);
                            self.fh_changed(2, &[p]);
                        }
                        return Ok(2);
                    }
                    3 => {
                        assert_eq!(r.handle, 2);
                        drop(owned.take().unwrap());
                    }
                    6 => fs::create_dir(path.unwrap())?,
                    9 => {
                        assert_eq!(r.flags, 512);
                        fs::remove_dir(path.unwrap())?;
                    }
                    16 => {
                        assert_eq!(r.handle, 1);
                        borrowed.unwrap().set_len(r.b)?;
                    }
                    17 if r.flags == 1 => {
                        assert_eq!(r.handle, 2);
                        owned.as_ref().unwrap().sync_all()?;
                    }
                    17 => {
                        assert_eq!(r.handle, 1);
                        sync(borrowed.unwrap())?;
                    }
                    #[cfg(any(test, feature = "powercut-native"))]
                    19 => self.record(|| {
                        Ok(match r.a {
                            2 => NativeOp::Create(
                                owned.as_ref().unwrap().metadata()?.ino(),
                                path.unwrap().to_owned(),
                            ),
                            6 => NativeOp::Mkdir(path.unwrap().to_owned()),
                            16 => NativeOp::Truncate(
                                borrowed.unwrap().metadata()?.ino(),
                                r.b as usize,
                            ),
                            17 => NativeOp::Sync(borrowed.unwrap().metadata()?.ino()),
                            22 => NativeOp::Directory(path.unwrap().to_owned()),
                            108 => NativeOp::Rmdir(path.unwrap().to_owned()),
                            _ => unreachable!(),
                        })
                    })?,
                    #[cfg(test)]
                    24 => return Ok(self.medium.borrow_mut().sync().into()),
                    #[cfg(test)]
                    25 => self.medium.borrow_mut().grow(borrowed.unwrap(), r.b)?,
                    _ => unreachable!(),
                }
                Ok(0)
            })();
            let (n, errno) = match result {
                Ok(n) => (n, 0),
                Err(e) => {
                    let errno = e.raw_os_error().unwrap_or(match e.kind() {
                        io::ErrorKind::NotFound => 2,
                        io::ErrorKind::PermissionDenied => 13,
                        io::ErrorKind::StorageFull => 28,
                        _ => 5,
                    });
                    error = Some(e);
                    (u64::MAX, errno as u64)
                }
            };
            log.extend([n, errno, 0, 0, 0, 0]);
        }
    }
    pub fn fresh(&mut self, path: &Path) -> io::Result<File> {
        self.latch(|n| n.fh_control(2, Some(path), None, 0).map(Option::unwrap))
    }
    pub fn resize(&mut self, file: &File, len: u64) -> io::Result<()> {
        self.latch(|n| n.try_resize(file, len))
    }
    pub(super) fn try_resize(&mut self, file: &File, len: u64) -> io::Result<()> {
        self.fh_control(16, None, Some(file), len).map(drop)
    }
    pub fn mkdir(&mut self, dir: &Path) -> io::Result<()> {
        self.latch(|n| n.fh_control(6, Some(dir), None, 0).map(drop))
    }
    pub fn rmdir(&mut self, dir: &Path) -> io::Result<()> {
        self.latch(|n| n.fh_control(108, Some(dir), None, 0).map(drop))
    }
    pub fn directory(&mut self, dir: &Path) -> io::Result<()> {
        self.latch(|n| {
            #[cfg(any(test, feature = "observe"))]
            n.fh_work(22, 0, 0);
            n.fh_control(22, Some(dir), None, 0).map(drop)
        })
    }
    pub fn barrier(&mut self, file: &File) -> io::Result<()> {
        self.latch(|n| n.try_barrier(file))
    }
    pub(super) fn try_barrier(&mut self, file: &File) -> io::Result<()> {
        #[cfg(any(test, feature = "observe"))]
        self.fh_work(17, 0, 0);
        self.fh_control(17, None, Some(file), 0).map(drop)
    }
}

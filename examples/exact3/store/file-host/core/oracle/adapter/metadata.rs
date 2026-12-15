// Keep the OS metadata object and observer's original error outside K.
// K chooses which effect can run, absence versus failure and latch edits.
impl Names {
    pub fn read(&mut self, path: &Path) -> io::Result<()> {
        self.fh_probe(107, path).map(drop)
    }
    pub fn exists(&mut self, path: &Path) -> io::Result<bool> {
        self.metadata(path).map(|m| m.is_some())
    }
    pub(super) fn metadata(&mut self, path: &Path) -> io::Result<Option<fs::Metadata>> {
        self.fh_probe(106, path)
    }
    fn fh_probe(&mut self, op: u32, path: &Path) -> io::Result<Option<fs::Metadata>> {
        let mut req = fh_k::FhIo {
            op,
            ..Default::default()
        };
        #[cfg(any(test, feature = "powercut-native"))]
        {
            req.flags |= 2;
        }
        #[cfg(test)]
        if op == 107 && self.medium.borrow().defect == super::explore_tests::Defect::ReadStops {
            req.flags |= 4;
        }
        let initial = self.as_names();
        let mut log = Vec::new();
        let mut error = None;
        let mut metadata = None;
        loop {
            let mut state = initial;
            let step = fh_k::fh_metadata_step(&mut state, &req, &log).unwrap();
            assert_eq!(step.index as usize, log.len() / 6);
            let result = match step.op {
                0 => {
                    if op == 107 {
                        self.armed = state.armed != 0;
                        if let Some(e) = &error {
                            self.fh_latch_payload(&state, step.a as u32, e);
                        }
                    }
                    if step.flags != 0 {
                        return Err(error.expect("invalid probe history"));
                    }
                    if op == 106 && step.a == 1 {
                        return Ok(Some(metadata.unwrap()));
                    }
                    return Ok(None);
                }
                #[cfg(any(test, feature = "powercut-native"))]
                19 => self.record(|| {
                    Ok(match step.a {
                        106 => NativeOp::Exists(path.to_owned()),
                        107 => NativeOp::Read(path.to_owned()),
                        _ => unreachable!(),
                    })
                }),
                5 => path.symlink_metadata().map(|m| metadata = Some(m)),
                _ => unreachable!(),
            };
            let (n, errno) = match result {
                Ok(()) => (0, 0),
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
}

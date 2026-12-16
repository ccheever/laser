use crate::k;

fn trap(e: impl std::fmt::Debug) -> SecretStoreError {
    SecretStoreError::Io {
        message: format!("desktop failure: {e:?}"),
    }
}

fn slot_text(kind:u32,name:&str,pid:u32,seq:u64,attempt:u32)->Result<String,SecretStoreError> {
    let mut dst=vec![0;name.len()+64];
    let n=k::sec_slot_text(kind,name.as_bytes(),pid,seq,attempt,&mut dst).map_err(trap)? as usize;
    if n==0 || n>dst.len() {return Err(trap(n))}
    dst.truncate(n);
    String::from_utf8(dst).map_err(trap)
}

impl SecretScope {
    pub fn canonical_target_name(&self, key: &str) -> Result<String, SecretStoreError> {
        let group = self.app_group.as_deref().unwrap_or("");
        let drive = self.drive_scope.as_deref().unwrap_or("");
        let mut dst = vec![0; 64 + 3 * (self.app_id.len() + group.len() + drive.len() + key.len())];
        let n = k::sec_target(
            self.app_id.as_bytes(),
            group.as_bytes(),
            drive.as_bytes(),
            key.as_bytes(),
            self.app_group.is_some(),
            self.drive_scope.is_some(),
            &mut dst,
        )
        .map_err(trap)?;
        if (1..=4).contains(&n) {
            return Err(SecretStoreError::InvalidKey {
                reason: slot_text(n,"",0,0,0)?,
            });
        }
        if n as usize > dst.len() {
            return Err(trap(n));
        }
        dst.truncate(n as usize);
        String::from_utf8(dst).map_err(trap)
    }
}

impl<B: OsCredentialBackend> DesktopSecretStore<B> {
    fn route(&self) -> Result<Option<&JournaledFileFallback>, SecretStoreError> {
        let (probe, reason) = match self.os_backend.probe() {
            OsStoreProbe::Available => (0, String::new()),
            OsStoreProbe::Locked { reason } => (1, reason),
            OsStoreProbe::Absent => (2, String::new()),
        };
        let linux = probe == 2 && self.os_backend.platform() == DesktopPlatform::LinuxSecretService;
        match k::sec_route(probe, linux, self.linux_fallback.is_some()).map_err(trap)? {
            0 => Ok(None),
            1 => Ok(Some(self.linux_fallback.as_ref().unwrap())),
            2 => Err(SecretStoreError::Unavailable { reason }),
            3 => Err(SecretStoreError::Unavailable {
                reason:
                    "Linux Secret Service absent and no journaled fallback directory configured"
                        .into(),
            }),
            _ => Err(SecretStoreError::Unavailable {
                reason: "OS credential store unavailable on this platform".into(),
            }),
        }
    }
    pub fn read_secret(&self, name: &str) -> Result<Option<String>, SecretStoreError> {
        let target = self.scope.canonical_target_name(name)?;
        match self.route()? {
            None => self.os_backend.read_target(&target),
            Some(fb) => fb.read(&target),
        }
    }
    pub fn write_secret(&self, name: &str, value: Option<&str>) -> Result<(), SecretStoreError> {
        let target = self.scope.canonical_target_name(name)?;
        match self.route()? {
            None => self.os_backend.write_target(&target, value),
            Some(fb) => fb.write(&target, value),
        }
    }
}

fn slot(
    s: &[u8],
    key: &str,
    value: &str,
    op: u32,
) -> Result<(u32, u64, Vec<u8>), SecretStoreError> {
    let capacity = k::sec_slot_size(
        s.len().try_into().map_err(trap)?,
        key.as_bytes(), value.as_bytes(), op,
    ).map_err(trap)? as usize;
    if capacity == 0 {
        return Err(trap("slot capacity"));
    }
    let mut dst = Vec::new();
    dst.try_reserve_exact(capacity).map_err(trap)?;
    dst.resize(capacity, 0);
    let mut result = [0; 2];
    let status = k::sec_slot(
        s,
        key.as_bytes(),
        value.as_bytes(),
        op,
        &mut dst,
        &mut result,
    )
    .map_err(trap)?;
    dst.truncate(result[1] as usize);
    match status {
        0..=2 => Ok((status, result[0], dst)),
        3 => Err(SecretStoreError::Io {
            message: "secret sequence overflow".into(),
        }),
        _ => Err(trap(status)),
    }
}

impl JournaledFileFallback {
    fn read_slot_in(&self, fd: &File, index: u8) -> Result<(u32, u64, Vec<u8>), SecretStoreError> {
        let Some(mut file) = open_nofollow_read_in(fd, &self.dir, Self::slot_name(index))? else {
            return Ok((0, 0, vec![]));
        };
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(io_err)?;
        let (status, seq, _) = slot(&bytes, "", "", 0)?;
        Ok((if status == 0 { 2 } else { 1 }, seq, bytes))
    }

    fn latest(&self, fd: &File) -> Result<Option<Vec<u8>>, SecretStoreError> {
        let (a, first, x) = self.read_slot_in(fd, 0)?;
        let (b, second, y) = self.read_slot_in(fd, 1)?;
        match k::sec_latest(a, b, first, second).map_err(trap)? {
            0 => Ok(Some(x)),
            1 => Ok(Some(y)),
            2 => Ok(None),
            _ => Err(SecretStoreError::Corrupted {
                reason: "both checksummed secret slots are corrupted".into(),
            }),
        }
    }

    pub fn read(&self, key: &str) -> Result<Option<String>, SecretStoreError> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let (fd, _flock) = self.open_dir_locked()?;
        let Some(s) = self.latest(&fd)? else {
            return Ok(None);
        };
        match slot(&s, key, "", 1)? {
            (2, _, _) => Ok(None),
            (0, _, v) => String::from_utf8(v).map(Some).map_err(trap),
            _ => Err(trap("invalid slot")),
        }
    }

    pub fn write(&self, key: &str, value: Option<&str>) -> Result<(), SecretStoreError> {
        let _guard = self.lock.lock().unwrap_or_else(|e| e.into_inner());
        let (fd, _flock) = self.open_dir_locked()?;
        let s = self.latest(&fd)?.unwrap_or_default();
        let (status, seq, bytes) = slot(
            &s,
            key,
            value.unwrap_or(""),
            if value.is_some() { 2 } else { 3 },
        )?;
        if status != 0 {
            return Err(trap(status));
        }
        use rustix::fs::{AtFlags, Mode, OFlags};
        let mode = Mode::RUSR | Mode::WUSR;
        let flags =
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let os_error = |e| io_err(std::io::Error::from(e));
        let mut step = 0;
        let mut error = None;
        let mut collision = false;
        let mut slot_name = "";
        let mut tmp = String::new();
        let mut nonce = 0;
        let mut file: Option<File> = None;
        loop {
            step = k::sec_commit(step, seq, error.is_some(), collision).map_err(trap)?;
            collision = false;
            let result = match step {
                1 | 2 => {
                    slot_name = Self::slot_name((step - 1) as u8);
                    refuse_symlink_in(&fd, &self.dir, slot_name)
                        .map(|()| nonce = self.next_tmp.fetch_add(1, Ordering::Relaxed))
                }
                32..=95 => {
                    tmp = slot_text(0,slot_name,std::process::id(),nonce,step-32)?;
                    match rustix::fs::openat(&fd, &tmp, flags, mode) {
                        Ok(f) => {
                            file = Some(File::from(f));
                            Ok(())
                        }
                        Err(e) => {
                            collision = e == rustix::io::Errno::EXIST;
                            Err(os_error(e))
                        }
                    }
                }
                3 => rustix::fs::fchmod(file.as_ref().unwrap(), mode).map_err(os_error),
                4 => file.as_mut().unwrap().write_all(&bytes).map_err(io_err),
                5 => file.as_ref().unwrap().sync_all().map_err(io_err),
                6 => {
                    drop(file.take());
                    refuse_symlink_in(&fd, &self.dir, slot_name)
                }
                7 => rustix::fs::renameat(&fd, &tmp, &fd, slot_name).map_err(os_error),
                8 => {
                    let mut line = [0; 192];
                    let n = k::sec_journal(key.as_bytes(), seq, value.is_some(), &mut line)
                        .map_err(trap)?;
                    append_private_synced_in(
                        &fd,
                        &self.dir,
                        Self::journal_name(),
                        line.get(..n as usize).ok_or_else(|| trap(n))?,
                    )
                }
                9 => sync_dir_fd(&fd),
                10 => return Ok(()),
                11 => {
                    let _ = rustix::fs::unlinkat(&fd, &tmp, AtFlags::empty());
                    continue;
                }
                12 => return Err(error.unwrap()),
                13 => {
                    return Err(SecretStoreError::Io {
                        message: "unable to allocate unique temporary slot file".into(),
                    })
                }
                _ => unreachable!(),
            };
            error = result.err();
        }
    }
}

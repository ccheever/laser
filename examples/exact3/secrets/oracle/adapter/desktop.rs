use crate::k;

fn trap(e: impl std::fmt::Debug) -> SecretStoreError {
    SecretStoreError::Io {
        message: format!("desktop failure: {e:?}"),
    }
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
            let label = ["app_id", "app_group", "drive_scope", "secret key"][n as usize - 1];
            return Err(SecretStoreError::InvalidKey {
                reason: format!("{label} must be non-empty without control characters"),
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
    let n = s.len() + key.len() + value.len();
    if n > (i32::MAX as usize - 128) / 6 {
        return Err(trap("slot capacity"));
    }
    let mut scratch = vec![0; n];
    let mut tape = vec![0; s.len() + 3];
    let mut dst = vec![0; 6 * n + 128];
    let mut result = [0; 2];
    let status = k::sec_slot(
        s,
        key.as_bytes(),
        value.as_bytes(),
        op,
        &mut scratch,
        &mut tape,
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
        let file = Self::slot_name((seq % 2) as u8);
        refuse_symlink_in(&fd, &self.dir, file)?;
        let tmp = self.next_tmp.fetch_add(1, Ordering::Relaxed);
        write_atomic_private_in(&fd, &self.dir, file, &bytes, tmp)?;
        let mut line = [0; 192];
        let n = k::sec_journal(key.as_bytes(), seq, value.is_some(), &mut line).map_err(trap)?;
        append_private_synced_in(
            &fd,
            &self.dir,
            Self::journal_name(),
            line.get(..n as usize).ok_or_else(|| trap(n))?,
        )?;
        sync_dir_fd(&fd)
    }
}

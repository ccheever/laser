use crate::k;

fn trap(e: impl std::fmt::Debug) -> SecretStoreError {
    SecretStoreError::Io {
        message: format!("desktop failure: {e:?}"),
    }
}

fn digest(data: &[u8], seq: Option<u64>) -> String {
    let mut hash = [0; 64];
    assert!(k::sec_digest(data, seq.is_some(), seq.unwrap_or(0), &mut hash).unwrap());
    String::from_utf8(hash.to_vec()).unwrap()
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

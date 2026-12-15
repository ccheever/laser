impl SecretError {
    fn parts(&self) -> (u32, &str) {
        match self {
            Self::UnavailableBeforeFirstUnlock(m) => (0, m),
            Self::InvalidName(m) => (1, m),
            Self::Unavailable(m) => (2, m),
            Self::Io(m) => (3, m),
            Self::InvalidData(m) => (4, m),
            Self::Busy => (5, ""),
            Self::DurabilityUnknown(m) => (6, m),
        }
    }
    pub fn prefix(&self) -> &'static str {
        PREFIXES[k::sec_prefix(self.parts().0).unwrap() as usize]
    }
}
impl fmt::Display for SecretError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (tag, message) = self.parts();
        let mut dst = vec![0; message.len() + 96];
        let n = k::sec_display(tag, message.as_bytes(), &mut dst).map_err(|_| fmt::Error)?;
        f.write_str(
            std::str::from_utf8(dst.get(..n as usize).ok_or(fmt::Error)?)
                .map_err(|_| fmt::Error)?,
        )
    }
}
fn name_result(name: &str, app: bool) -> Result<(), SecretError> {
    let status = k::sec_name(name.as_bytes(), app).map_err(store_error)?;
    if status == 0 {
        return Ok(());
    }
    let mut dst = vec![0; name.len() + 64];
    let n = k::sec_invalid(name.as_bytes(), status, &mut dst).map_err(store_error)?;
    dst.truncate(n as usize);
    Err(SecretError::InvalidName(
        String::from_utf8(dst).map_err(store_error)?,
    ))
}
pub fn check_name(name: &str) -> Result<(), SecretError> {
    name_result(name, false)
}
pub fn check_app_name(name: &str) -> Result<(), SecretError> {
    name_result(name, true)
}

fn reason(tag: u32) -> String {
    let mut dst = [0;128];
    let n = k::sec_reason(tag, &mut dst).unwrap();
    std::str::from_utf8(&dst[..n as usize]).unwrap().to_owned()
}

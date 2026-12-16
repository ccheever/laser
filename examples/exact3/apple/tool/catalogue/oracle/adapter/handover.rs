fn at_handoff_display(role: u32, base: &[u8], part: Option<&[u8]>) -> Vec<u8> {
    let mut dst = vec![0; base.len()+part.unwrap_or_default().len()+32];
    let n = crate::at_bridge::at_catalogue_display(role, part.is_some(), base, part.unwrap_or_default(), &mut dst).unwrap();
    assert!(n >= 0 && n as usize <= dst.len());
    dst.truncate(n as usize);
    dst
}

#[cfg(test)]
fn fixture_directory(name: &str) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    let target = std::env::var_os("CARGO_TARGET_DIR");
    let base = at_handoff_display(1, root().as_os_str().as_encoded_bytes(),
                                  target.as_deref().map(std::ffi::OsStr::as_encoded_bytes));
    let leaf = at_handoff_display(4, name.as_bytes(), Some(std::process::id().to_string().as_bytes()));
    std::ffi::OsString::from_vec(at_handoff_display(2, &base, Some(&leaf))).into()
}

fn at_handoff_read(simulator: bool) -> Result<PathBuf> {
    let mut directory = None;
    let mut answer = None;
    let mut error = None;
    let mut observed = 0;
    let mut phase = 0;
    loop {
        phase = crate::at_bridge::at_catalogue_handoff(phase, observed).unwrap();
        observed = match phase {
            1 => {
                directory = tier_prebuilt(simulator);
                u32::from(directory.is_some())
            }
            2 => match private_prebuilt(directory.as_ref().unwrap()) {
                Ok(value) => { answer = value; u32::from(answer.is_some()) }
                Err(e) => { error = Some(e); 2 }
            }
            3 => return Ok(answer.unwrap()),
            4 => return Catalogue::load(simulator)?.read(simulator),
            5 => return Err(error.unwrap()),
            _ => unreachable!("invalid handoff request"),
        };
    }
}

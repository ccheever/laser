fn at_tier_error(issue: u32, simulator: bool, text: &str) -> Failure {
    let mut bytes = vec![0; text.len() + 192];
    let n = crate::at_bridge::at_catalogue_tier_error(issue, simulator, text.as_bytes(), &mut bytes)
        .expect("K tier diagnostic");
    assert!(n > 0 && n as usize <= bytes.len());
    bytes.truncate(n as usize);
    Failure::environment(String::from_utf8(bytes).expect("K tier UTF-8"))
}

fn at_tier_stamp(directory: &Path, private: bool, simulator: bool, expected: &str) -> Result<Option<PathBuf>> {
    use std::os::unix::ffi::OsStrExt;
    let mut phase = 0;
    let mut ok = false;
    let mut missing = false;
    let mut stamp = Vec::new();
    loop {
        let code = crate::at_bridge::at_catalogue_verify(
            phase, private, ok, missing, &stamp, expected.as_bytes(),
        ).expect("K stamp check");
        phase = code;
        match code {
            1 => {
                let meta = directory.symlink_metadata();
                ok = meta.as_ref().is_ok_and(|m| m.is_dir());
                missing = meta.is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
            }
            2 => {
                let raw = directory.as_os_str().as_bytes();
                let mut path = vec![0; raw.len() + 8];
                let n = crate::at_bridge::at_catalogue_stamp_path(raw, &mut path).expect("K stamp path");
                let read = fs::read(Path::new(std::ffi::OsStr::from_bytes(&path[..n as usize])));
                ok = read.is_ok();
                stamp = read.unwrap_or_default();
            }
            3 => return Ok(Some(directory.to_owned())),
            4 => return Ok(None),
            5 if private => return Err(at_tier_error(2, simulator, &directory.display().to_string())),
            5 => return Err(at_tier_error(3, simulator, expected)),
            _ => panic!("invalid K stamp request {code}"),
        }
    }
}

fn at_tier_names(name: &str) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let names = std::env::var_os("EXACT_HOURLY_PREBUILT").unwrap_or_default();
    crate::at_bridge::at_catalogue_hourly_declared(names.as_bytes(), name.as_bytes())
        .expect("K hourly names")
}

fn at_tier_route(prepare: bool, simulator: bool) -> u32 {
    use std::os::unix::ffi::OsStrExt;
    let publishes = std::env::var_os("EXACT_HOURLY_PUBLISHES");
    let declared = at_tier_names(names(simulator).2);
    let code = crate::at_bridge::at_catalogue_prepare(
        prepare, simulator, declared, publishes.is_some(),
        publishes.as_deref().unwrap_or_default().as_bytes(),
    ).expect("K tier routing");
    code
}

fn at_tier_dispatch(prepare: bool, simulator: bool) -> Result<PathBuf> {
    match at_tier_route(prepare, simulator) {
        1 => Catalogue::load(simulator)?.read(simulator),
        2 => {
            if let Some(dir) = tier_prebuilt(simulator) {
                if let Some(path) = private_prebuilt(&dir)? { return Ok(path); }
            }
            Catalogue::load(simulator)?.read(simulator)
        }
        3 => publish(simulator, Catalogue::load(simulator)?, None, store::Store::machine),
        4 => {
            let handoff = tier_prebuilt(simulator);
            publish(simulator, Catalogue::load(simulator)?, handoff.as_deref(), store::Store::machine)
        }
        5 => Err(at_tier_error(1, simulator, "")),
        _ => panic!("invalid K catalogue route"),
    }
}

pub(super) fn declared(name: &str) -> bool {
    at_tier_names(name)
}

fn reads(publishes: Option<&str>, declared: bool, resource: &str) -> bool {
    let answer = crate::at_bridge::at_catalogue_reads(
        publishes.is_some(), publishes.unwrap_or_default().as_bytes(), declared, resource.as_bytes(),
    ).expect("K reader permission");
    answer
}

fn tier_prebuilt(simulator: bool) -> Option<PathBuf> {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let products = std::env::var_os("EXACT_HOURLY_PRODUCTS").unwrap_or_default();
    let mut dst = vec![0; products.len() + 64];
    let n = crate::at_bridge::at_catalogue_tier(products.as_bytes(), simulator, &mut dst)
        .expect("K private directory");
    if n == 0 { return None; }
    dst.truncate(n as usize);
    Some(std::ffi::OsString::from_vec(dst).into())
}

fn private_prebuilt(directory: &Path) -> Result<Option<PathBuf>> {
    at_tier_stamp(directory, true, false, "")
}

fn verify(directory: &Path, simulator: bool, expected: &str) -> Result<()> {
    at_tier_stamp(directory, false, simulator, expected).map(|_| ())
}

pub(super) fn read(simulator: bool) -> Result<PathBuf> {
    at_tier_dispatch(false, simulator)
}

pub(crate) fn prepare(simulator: bool) -> Result<PathBuf> {
    at_tier_dispatch(true, simulator)
}

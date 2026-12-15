pub fn world_stem(package: &str) -> Result<String, String> {
    let span = ffi::at_world_stem(package.as_bytes()).unwrap();
    let a = (span >> 32) as usize;
    let b = span as u32 as usize;
    match (a, b) {
        (1, 0) => Err(format!(
            "invalid world package name {package:?}; use an ASCII Cargo package name"
        )),
        (2, 0) => Err(format!(
            "world package {package:?} produces an invalid shader/world stem \"\""
        )),
        _ => Ok(package[a..b].to_owned()),
    }
}

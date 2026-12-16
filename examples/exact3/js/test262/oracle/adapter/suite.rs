pub fn flagged(line: &str) -> bool {
    crate::ffi::t262_flagged(line.as_bytes()).unwrap()
}
pub fn resolve(test_path: &str, specifier: &str) -> Option<String> {
    let mut dst = vec![0; test_path.len() + specifier.len() + 1];
    let n = crate::ffi::t262_resolve(test_path.as_bytes(), specifier.as_bytes(), &mut dst).unwrap();
    match n {
        -1 => None,
        0.. => {
            dst.truncate(n as usize);
            Some(String::from_utf8(dst).unwrap())
        }
        _ => unreachable!(),
    }
}

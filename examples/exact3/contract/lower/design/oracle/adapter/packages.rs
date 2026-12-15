pub fn banded(band: usize, line: u32) -> u32 {
    crate::ffi::cl_package_band_line(band as u32, line).unwrap()
}

pub(crate) fn band(line: u32) -> Option<(usize, u32)> {
    let value = crate::ffi::cl_theme_packages_band(line).unwrap();
    (value != u64::MAX).then_some(((value >> 32) as usize, value as u32))
}

pub fn unband(message: &str) -> String {
    let mut dst = vec![0; message.len()];
    let n = crate::ffi::cl_package_unband(message.as_bytes(), &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

pub(crate) fn namespace(package: &str) -> &str {
    let offset = crate::ffi::cl_theme_packages_namespace(package.as_bytes()).unwrap();
    &package[offset as usize..]
}

pub(crate) fn span(sources: &[u32], line: u32, col: u32) -> Option<Span> {
    let mut s = [0; 5];
    match crate::ffi::cl_theme_packages_span(sources, line, col, &mut s).unwrap() {
        0 => None,
        1 => Some(Span::at(s[1], s[2], s[3], s[0])),
        _ => panic!("bad package span status"),
    }
}

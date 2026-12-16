pub(crate) fn param_lines(
    design: &exact_forma::Design,
    params: &[crate::params::ParamToken],
    identities: &[String],
    file: &File,
) -> Vec<(u32, u32, LowerError)> {
    fn pair(bytes: &mut Vec<u8>, key: &str, value: Option<&str>) {
        bytes.extend(u32::try_from(key.len()).unwrap().to_le_bytes());
        let len = value.map_or(u32::MAX, |s| u32::try_from(s.len()).unwrap());
        bytes.extend(len.to_le_bytes());
        bytes.extend(key.as_bytes());
        bytes.extend(value.unwrap_or_default().as_bytes());
    }
    let mut data = Vec::new();
    let mut packages = Vec::new();
    let mut exports = Vec::new();
    for p in params {
        pair(&mut data, &p.full, Some(&p.token));
    }
    for name in identities {
        pair(&mut data, name, None);
    }
    for package in &file.library_packages {
        pair(&mut packages, package, Some(""));
    }
    for id in &file.library {
        pair(&mut exports, id, Some(""));
    }
    let mut scratch = Vec::new();
    let mut dst = Vec::new();
    let mut errors = Vec::new();
    for entry in &design.params {
        let name = &entry.name;
        // The longest ambiguity lists each distinct owner once. The pair
        // headers cover separators and quoting. A short-name error quotes
        // the query and up to two component prefixes.
        let size = data.len().saturating_add(name.value.len().saturating_mul(3))
            .saturating_add(256).min(u32::MAX as usize);
        scratch.resize(size, 0);
        dst.resize(size, 0);
        let result = cl_ffi::cl_anatomy_param_diagnostic(
            &data, name.value.as_bytes(), &packages, &exports, &mut scratch, &mut dst,
        ).unwrap();
        assert_ne!(result as u32, u32::MAX);
        let id = match result >> 32 {
            0 | 3 => continue,
            1 => "forma-package-unknown",
            2 => "forma-param-short-library",
            _ => panic!("invalid parameter diagnostic"),
        };
        let message = String::from_utf8(dst[..result as u32 as usize].to_vec()).unwrap();
        errors.push((name.line, name.col, LowerError { id, message, span: Span::default() }));
    }
    errors
}

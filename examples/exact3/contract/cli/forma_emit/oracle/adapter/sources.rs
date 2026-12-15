fn source_pairs(fields: &[&str], missing: bool) -> Vec<(String, String)> {
    let data = crate::fe::packet(missing as usize, 0, fields);
    let output = crate::fe::call(crate::fe::ffi::cli_fe_sources, &data);
    crate::fe::pairs(&output).map(|(_, a, b)| (a, b)).collect()
}

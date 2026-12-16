fn source_pairs(fields: &[&str], missing: bool) -> Vec<(String, String)> {
    if fields.iter().any(|s| s.len() > crate::fe::PART) {
        let mut rows = Vec::new();
        for pair in fields.chunks_exact(2) {
            for s in pair {
                crate::fe::lend(s).unwrap();
            }
            let name = if missing {
                source_pairs(&["", ""], true).pop().unwrap().0
            } else {
                pair[0].to_owned()
            };
            rows.push((name, pair[1].to_owned()));
        }
        return crate::fe::ordered_sources(rows);
    }
    let data = crate::fe::packet(missing as usize, 0, fields);
    let output = crate::fe::call(crate::fe::ffi::cli_fe_sources, &data);
    crate::fe::pairs(&output).map(|(_, a, b)| (a, b)).collect()
}

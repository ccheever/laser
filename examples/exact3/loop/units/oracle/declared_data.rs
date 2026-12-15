fn lo_declaration_data(catalog: &Units) -> (Vec<u64>, usize, usize, String) {
    let mut keys = Vec::new();
    let mut text = String::new();
    for row in &catalog.units {
        if let Some(pkg) = &row.package {
            keys.push((text.len() as u64) << 32 | pkg.len() as u64);
            text.push_str(pkg);
        }
    }
    let packages = keys.len();
    for row in &catalog.units {
        if let Some(source) = &row.source {
            keys.push((text.len() as u64) << 32 | source.len() as u64);
            text.push_str(source);
        }
    }
    let split = keys.len();
    for path in catalog.units.iter().flat_map(|u| &u.paths) {
        keys.push((text.len() as u64) << 32 | path.len() as u64);
        text.push_str(path);
    }
    (keys, packages, split, text)
}

fn dependencies(data: &str) -> Result<impl Iterator<Item = PathBuf> + '_> {
    use crate::at_bridge as k;
    let mut bytes = vec![0; data.len()];
    let mut cuts = vec![0; data.len() / 2 + 1];
    let count = k::at_audit_rule(data.as_bytes(), &mut bytes, &mut cuts)
        .expect("K dependency paths");
    if count == -1 {
        let mut text = [0; 64];
        let n = k::at_audit_rule_error(&mut text).expect("K dependency diagnostic");
        return Err(std::str::from_utf8(&text[..n as usize]).expect("diagnostic UTF-8").to_owned().into());
    }
    let mut begin = 0;
    let mut paths = Vec::new();
    for &end in &cuts[..usize::try_from(count).expect("K dependency count")] {
        let text = std::str::from_utf8(&bytes[begin..end as usize]).expect("K dependency UTF-8");
        paths.push(PathBuf::from(text));
        begin = end as usize;
    }
    Ok(paths.into_iter())
}

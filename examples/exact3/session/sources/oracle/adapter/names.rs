fn source_name(path: &Path, origin: &contract::Origin, app: &Path) -> Result<String, String> {
    let package = match origin {
        contract::Origin::Package { root, .. } => Some(root.as_path()),
        _ => None,
    };
    let relative = |root: &Path, name: Option<&[u8]>| {
        let rest = path.strip_prefix(root).ok()?.to_string_lossy();
        let package = name.unwrap_or_default();
        let mut dst = vec![0; package.len() + 1 + rest.len()];
        let n = k::ses_sources_name(package, rest.as_bytes(), name.is_some(), &mut dst).unwrap();
        dst.truncate(n.try_into().unwrap());
        Some(String::from_utf8(dst).unwrap())
    };
    for dir in path.ancestors().skip(1) {
        let request = k::ses_sources_parent(
            package.is_some_and(|root| dir.starts_with(root)),
            app.starts_with(dir),
            package == Some(dir),
        )
        .unwrap();
        if request == 0 {
            break;
        }
        if let Ok(text) = std::fs::read(dir.join("package.json")) {
            let mut dst = vec![0; text.len()];
            let n = k::ses_sources_manifest(&text, &mut dst).unwrap();
            if let Ok(len) = usize::try_from(n) {
                if let Some(name) = relative(dir, Some(&dst[..len])) {
                    return Ok(name);
                }
            }
        }
        if request == 2 {
            break;
        }
    }
    relative(app, None).ok_or_else(|| {
        "an app source lacks a public name; name its package before reopening".into()
    })
}

pub fn why(site: &Path, element: &str) -> Result<Range, String> {
    let read = std::fs::read(site.join("provenance.json"));
    let ok = read.is_ok();
    let data = read.unwrap_or_else(|e| e.to_string().into_bytes());
    let mut status = [0];
    let mut dst = vec![0; data.len() + element.len() + 256];
    let n = k::web_why(&data, element.as_bytes(), ok, &mut status, &mut dst).unwrap();
    if n == -3 {
        return Err("Invalid provenance schema".into());
    }
    dst.truncate(usize::try_from(n).unwrap());
    if status[0] != 0 {
        return Err(String::from_utf8(dst).unwrap());
    }
    Ok(serde_json::from_slice(&dst).unwrap())
}

pub fn record(src: &[u32], dst: &[u32]) {
    use std::io::Write;
    let Some(path) = std::env::var_os("LENGTHS_TRACE") else {
        return;
    };
    let mut data = Vec::new();
    for x in [src.len() as u32, dst.len() as u32]
        .iter()
        .chain(src)
        .chain(dst)
    {
        data.extend(x.to_le_bytes());
    }
    std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap()
        .write_all(&data)
        .unwrap();
}
pub fn resolved<const N: usize>(answer: Result<[Option<U>; N], UnitDiagnostic>) -> Vec<u32> {
    match answer {
        Ok(v) => {
            let mut a = vec![0];
            a.extend(v.into_iter().flat_map(opt));
            a
        }
        Err(e) => vec![diag(e)],
    }
}
pub fn sides(answer: Result<[U; 4], UnitDiagnostic>) -> Vec<u32> {
    match answer {
        Ok(v) => {
            let mut a = vec![0];
            a.extend(v.map(raw));
            a
        }
        Err(e) => vec![diag(e)],
    }
}
pub fn changed(s: &TextStyle, result: &Result<(), LayoutRefusal>) -> Vec<u32> {
    let mut v = refused(result).to_vec();
    v.extend(opt(s.line_height));
    v.push(s.properties.is_some() as u32);
    v.extend_from_slice(&style(40, s)[1..16]);
    v
}

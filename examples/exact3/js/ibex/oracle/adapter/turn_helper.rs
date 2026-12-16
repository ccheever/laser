fn ibx_text(key: u32) -> String {
    let mut dst = [0; 96];
    let n = crate::k::ibx_turn_text(key, &mut dst).unwrap();
    std::str::from_utf8(&dst[..n as usize]).unwrap().to_owned()
}

pub(crate) fn ibx_diagnostic(kind: u32, name: &str, detail: &str) -> String {
    let mut dst = vec![0; name.len() + detail.len() + 96];
    let end = crate::k::ibx_diagnostic(kind, name.as_bytes(), detail.as_bytes(), &mut dst).unwrap();
    dst.truncate(end as usize);
    String::from_utf8(dst).unwrap()
}

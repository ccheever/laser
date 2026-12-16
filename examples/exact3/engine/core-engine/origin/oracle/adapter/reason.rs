fn origin_reason(tag: u32, detail: &str) -> String {
    let mut dst = vec![0; detail.len() + 64];
    let len = k::ce_origin_reason(tag, detail.as_bytes(), &mut dst).unwrap();
    dst.truncate(u32::try_from(len).unwrap() as usize);
    String::from_utf8(dst).unwrap()
}

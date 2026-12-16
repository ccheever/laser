fn refusal_page(family: u8, code: i32, kind: u8, name: &str) -> String {
    let mut bytes = vec![0; name.len() + 128];
    let n = k::web_design_error(family, code, kind, name.as_bytes(), &mut bytes).unwrap();
    bytes.truncate(usize::try_from(n).unwrap());
    String::from_utf8(bytes).unwrap()
}
fn message(status: i64, kind: u8, name: &str) -> String {
    refusal(1, i32::try_from(status).unwrap(), kind, name)
}
fn design_refused(code: i32, name: &str) -> String {
    refusal(0, code, 0, name)
}

fn refusal(family: u8, code: i32, kind: u8, name: &str) -> String {
    refusal_bounded(family, code, kind, name, 8 << 20)
}

fn refusal_bounded(family: u8, code: i32, kind: u8, mut name: &str, width: usize) -> String {
    if name.len() <= width {
        return refusal_page(family, code, kind, name);
    }
    // The error forms contain no NUL. Ask K which template takes a
    // name and copy each rendered name fragment by byte offset, even
    // when the name itself contains the sentinel.
    let template = refusal_page(family, code, kind, "\0");
    let Some((head, tail)) = template.split_once('\0') else {
        return template;
    };
    let mut result = String::with_capacity(head.len() + name.len() + tail.len());
    result.push_str(head);
    while !name.is_empty() {
        let n = name.floor_char_boundary(width.min(name.len()));
        let page = refusal_page(family, code, kind, &name[..n]);
        result.push_str(&page[head.len()..head.len() + n]);
        name = &name[n..];
    }
    result.push_str(tail);
    result
}

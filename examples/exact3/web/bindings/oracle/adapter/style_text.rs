fn style_text(op: u32, value: &str, name: &str, other: &str) -> String {
    let mut dst = vec![0; value.len() + name.len() + other.len() + 128];
    loop {
        let n = crate::web_k::web_bindings_style_text(
            op,
            value.as_bytes(),
            name.as_bytes(),
            other.as_bytes(),
            &mut dst,
        )
        .unwrap();
        if n == -1 {
            dst.resize(crate::web_k::next_capacity(dst.len()).expect("binding output exceeds K slice length"), 0);
            continue;
        }
        dst.truncate(n.try_into().unwrap());
        return String::from_utf8(dst).unwrap();
    }
}

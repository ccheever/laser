    use alloc::{borrow::Cow, string::String, vec::Vec};
    let mut dst = Vec::new();
    loop {
        match core_k::core_apply_text_transform(text.as_bytes(), transform, &mut dst).unwrap() {
            -3 => return Cow::Borrowed(text),
            -1 => dst.resize(text.len().max(dst.len().checked_mul(2).unwrap()), 0),
            n if n >= 0 => {
                dst.truncate(n as usize);
                return Cow::Owned(String::from_utf8(dst).unwrap());
            }
            n => panic!("transform status {n}"),
        }
    }

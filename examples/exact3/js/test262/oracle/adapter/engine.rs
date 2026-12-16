// Runtime projection of K profile bytes into Engine's required static slices.
fn profile_text(es: bool, field: u32) -> String {
    let mut buf = vec![0; 128];
    loop {
        let n = crate::ffi::t262_profile(es, field, &mut buf).unwrap();
        if n != u32::MAX {
            buf.truncate(n as usize);
            return String::from_utf8(buf).unwrap();
        }
        buf.resize(buf.len() * 2, 0);
    }
}
fn engine_name(es: bool) -> &'static str {
    static NAMES: [std::sync::OnceLock<String>; 2] = [const { std::sync::OnceLock::new() }; 2];
    NAMES[es as usize].get_or_init(|| profile_text(es, 0))
}
fn profile_list(es: bool, field: u32) -> &'static [&'static str] {
    static STORAGE: [std::sync::OnceLock<String>; 6] = [const { std::sync::OnceLock::new() }; 6];
    static VIEWS: [std::sync::OnceLock<Vec<&str>>; 6] = [const { std::sync::OnceLock::new() }; 6];
    let i = es as usize * 3 + field as usize - 1;
    let s = STORAGE[i].get_or_init(|| profile_text(es, field));
    VIEWS[i].get_or_init(|| s.split_ascii_whitespace().collect())
}
fn profile_for(es: bool) -> Profile {
    Profile {
        sloppy: false,
        can_block: false,
        unsupported: profile_list(es, 1),
        unsupported_prefixes: profile_list(es, 2),
        refused_calls: profile_list(es, 3),
    }
}
fn one_line(message: &str) -> String {
    let mut dst = vec![0; 960];
    let n = crate::ffi::t262_one_line(message.as_bytes(), &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

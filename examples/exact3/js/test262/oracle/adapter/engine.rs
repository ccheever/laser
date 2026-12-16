// The trait requires static strings. The generated literal projection
// only lends addresses for the bytes selected by the K profile.
fn engine_name(es: bool) -> &'static str {
    profile_list(es, 0)[0]
}

fn profile_list(es: bool, field: u32) -> &'static [&'static str] {
    let mut buf = vec![0; 128];
    loop {
        let n = crate::ffi::t262_profile(es, field, &mut buf).unwrap();
        if n != u32::MAX {
            return profile_view(&buf[..n as usize]);
        }
        extend_loan(&mut buf, 1);
    }
}

fn engine_text(event: u32, a: &str, b: &str) -> String {
    let mut buf = vec![0; (a.len() + b.len() + 64).min(u32::MAX as usize)];
    loop {
        let n = crate::ffi::t262_engine_text(event, a.as_bytes(), b.as_bytes(), &mut buf).unwrap();
        if n != u32::MAX {
            buf.truncate(n as usize);
            return String::from_utf8(buf).unwrap();
        }
        extend_loan(&mut buf, 1);
    }
}

fn test_host() -> String {
    let mut buf = vec![0; 512];
    loop {
        let n = crate::ffi::t262_host(&mut buf).unwrap();
        if n != u32::MAX {
            buf.truncate(n as usize);
            return String::from_utf8(buf).unwrap();
        }
        extend_loan(&mut buf, 1);
    }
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

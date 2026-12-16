use exact_apple_auth::exact_apple_auth_sheet_scheme as call;
use std::ptr;
use url::form_urlencoded::byte_serialize;

pub fn lit(s: &[u8]) -> String {
    let mut dst = String::from("b\"");
    for &c in s {
        if (32..127).contains(&c) && c != 34 && c != 92 {
            dst.push(c as char);
        } else {
            dst.push_str(&format!("\\x{c:02x}"));
        }
    }
    dst.push('"');
    dst
}

fn page(i: usize, cb: &[u8], url: &[u8], cap: usize, null: bool) {
    let mut out = [0u8; 96];
    let n = unsafe {
        call(
            cb.as_ptr(),
            cb.len(),
            url.as_ptr(),
            url.len(),
            if null {
                ptr::null_mut()
            } else {
                out.as_mut_ptr()
            },
            cap,
        )
    };
    let bytes = lit(&out[..n.max(0) as usize]);
    if let (Ok(c), Ok(u)) = (std::str::from_utf8(cb), std::str::from_utf8(url)) {
        match exact_apple_auth::sheet_scheme(c, u) {
            Ok(s) if !null && s.len() <= cap => assert_eq!(s.as_bytes(), &out[..n as usize]),
            Ok(_) => assert_eq!(n, -4),
            Err(e) => assert_eq!(e as isize, n),
        }
    }
    println!("pub fn test_aa_page_{i}() -> bool:\n\treturn aa_page_case(callback: {}, url: {}, cap: {cap}, null_dst: {null}, code: {n}, expected: {bytes})",lit(cb),lit(url));
}

pub fn pages() {
    let sheet = include_str!("../../tests/sheet.rs");
    let host = include_str!("../../tests/host.rs");
    let callback = sheet
        .split_once("const CALLBACK: &str = \"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    let good = host
        .split_once("let good = \"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap()
        .replace("\\(callback)", callback);
    let base = format!("https://idp.example/a?redirect_uri={callback}");
    let mut i = 0;
    let mut test = |cb: &[u8], url: &[u8], cap, null| {
        page(i, cb, url, cap, null);
        i += 1;
    };
    for size in [0, 4, 17, 18, 19, 64] {
        test(callback.as_bytes(), base.as_bytes(), size, false);
    }
    test(callback.as_bytes(), base.as_bytes(), 64, true);
    test(b"\xff", base.as_bytes(), 64, false);
    test(callback.as_bytes(), b"\xff", 64, false);
    test(b"https://x/y", base.as_bytes(), 64, false);
    test(
        callback.as_bytes(),
        base.replace("notebook", "other").as_bytes(),
        64,
        false,
    );
    for cb in [
        "",
        "https://app.example/oauth",
        "javascript:alert(1)",
        "notes:",
        " notes://x",
        "notes://login",
        "x:/",
        "x://",
        "x:///",
        "x://:80",
        "x://host:65535",
        "x://host:65536",
        "x://host:",
        "x://a@b",
        "x://a b",
        "x://a^b",
        "x:/a#b",
        "x:/a\n",
        "x:/a\0",
        "x:/a\\b",
        "x:/a\u{2000}",
        "x://[::1]/a",
        "x://[broken]/",
        "x://[::1]x",
        "x:/?code",
        "x:/?st%61te=s",
        "x:/?a&%61",
        "x:/?a+b&a%20b",
        "x:/?a=b&b=c",
        "x:/?x&y&x",
        "x:/?iss",
        "x:/?error",
        "x:/?error_description",
        "x:/?error_uri",
        "x:/?%ff&%fe",
        "x:/?&&",
        "x:/?=",
        "WS:/x",
        "wss:/x",
        "File:/x",
        "ftp:/x",
        "mailto:/x",
        "about:/x",
        "data:/x",
        "sms:/x",
        "blob:/x",
        "tel:/x",
        "1bad:/x",
        "Ab-C.1+z:/path",
        "app:/é",
        "app:/💡",
        "X://host",
        "x://?",
        "x:a",
        "bad",
    ] {
        let encoded = byte_serialize(cb.as_bytes()).collect::<String>();
        let url = format!("https://idp.example/authorize?redirect_uri={encoded}");
        test(cb.as_bytes(), url.as_bytes(), 64, false);
    }
    let cb = callback.as_bytes();
    for url in [good.clone(),good.replace(callback,"com.example.other:/oauth"),good.replace(callback,"com.exact.notebook:/elsewhere"),
        format!("https://idp.example/authorize?redirect_uri={callback}&state=s"),
        format!("https://idp.example/authorize?redirect_uri={callback}&redirect_uri=com.example.other:/oauth"),base.replace("redirect_uri","%72edirect%5Furi"),
        base.replace("redirect_uri","redirect+uri"),base.replace("redirect_uri=","redirect_uri&redirect_uri="),
        format!("{base}#&redirect_uri=x"),format!("{base}&redirect_uri={callback}"),
        "https://idp.example/?state=s".into(),"".into()] {
        test(cb,url.as_bytes(),64,false);
    }
    for url in [
        "ftp://idp.example/?redirect_uri=notes://login",
        "not a url",
        "https://idp.example/authorize?redirect_uri=notes://login",
    ] {
        test(b"notes://login", url.as_bytes(), 64, false);
    }
    for prefix in [
        "HTTP://user:pw@h:0",
        "https://h:65535",
        "https://h:65536",
        "https://h:x",
        " https://idp.example",
        "hT\ntps://ip",
        "http:",
        "http:h",
        "http:/h",
        "http://:80",
        "http://127.1",
        "http://[::1]",
        "http://[:::]",
        "http://é.test",
        "http://%65",
        "http://%GG",
        "https://a b",
        "http://foo.",
        "http://a..b",
        "http://256.0.0.1",
        "http://0xffffffff",
        "http://xn--bcher-kva.test",
    ] {
        test(
            cb,
            format!("{prefix}?redirect_uri={callback}").as_bytes(),
            64,
            false,
        );
    }
    // Same decoded length, unequal bytes, then the same name twice.
    for cb in ["x:/?a&%62", "x:/?a&%61", "x:/?a=1&b=2&%61", "x:/?ab&ac"] {
        let encoded = byte_serialize(cb.as_bytes()).collect::<String>();
        let url = format!("https://h/?redirect_uri={encoded}");
        test(cb.as_bytes(), url.as_bytes(), 64, false);
    }
    // Multiple failures in one call. Preserve the original C entry's
    // precedence even when the output is null and has no capacity.
    test(b"bad", b"\xff", 0, true);
    test(b"\xff", b"bad", 0, true);
    test(b"bad", b"not a url", 0, true);
    test(cb, b"not a url", 0, true);
    test(cb, b"https://h?redirect_uri=wrong", 0, true);
    test(cb, base.as_bytes(), 0, true);
    test(cb, base.as_bytes(), 18, true);
    for query in ["redirect_uri","redirect_uri=","redirect_uri=x&redirect_uri","redirect_uri=x&%72edirect_uri=y"] {
        test(cb, format!("https://h/?{query}").as_bytes(), 0, false);
    }

    for end in [" ", "\u{1f}", "!", " +", "\t "] {
        test(cb, format!("{base}{end}").as_bytes(), 64, false);
    }
    for value in ["x:/?x=1&y=2", "x:/?xy=1&yx=2", "x:/?x=1&x=2", "x:/?xy=1&%78y=2"] {
        let encoded = byte_serialize(value.as_bytes()).collect::<String>();
        test(value.as_bytes(), format!("https://h/?redirect_uri={encoded}").as_bytes(), 64, false);
    }
}

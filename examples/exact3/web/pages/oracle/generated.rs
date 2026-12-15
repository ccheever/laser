// Supplemental grammar stress. The private reference functions are
// included verbatim. The other comparators are independent Rust models.
include!(env!("LEAVES"));
include!(env!("BINDINGS"));

fn main() {
    let mut seed = 0x1774ffc1u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 16
    };
    let parts = [
        "",
        "/",
        "//",
        "/.",
        "/../",
        "?",
        "?id=1",
        "#",
        ":id",
        "%2f",
        "é",
        "🚲",
        "a",
        "\n",
        "\0",
        "/*head.patch-end*/",
        "\\",
        "\"",
        "/z",
        "a/",
        "\u{301}",
    ];
    let mut dst = [0; 2048];
    let mut count = 0;
    let mut invalid = 0;
    for i in 0..1_000_000 {
        let mut url = String::new();
        for _ in 0..next() % 10 {
            url.push_str(parts[next() as usize % parts.len()]);
        }
        let mut bytes = url.as_bytes().to_vec();
        if i % 17 == 0 {
            bytes.push(0xff);
        }
        let valid = std::str::from_utf8(&bytes).is_ok();
        let name = ffi::web_pages_name(&bytes).unwrap();
        let prefix = ffi::web_pages_cold(&bytes).unwrap();
        let file = ffi::web_static_pages_read(&bytes, &mut dst).unwrap();
        if !valid {
            invalid += 1;
            assert_eq!((name, prefix, file), (-2, -2, -2), "{bytes:?}");
            assert_eq!(
                ffi::web_pages_patch(true, false, &bytes, &mut dst).unwrap(),
                -2
            );
            assert_eq!(ffi::web_pages_redirect(&bytes, &mut dst).unwrap(), -2);
            assert_eq!(ffi::web_pages_host(true, &bytes).unwrap(), -2);
            continue;
        }
        count += 1;
        assert_eq!(name, authored_name(&url).len() as i64, "{url:?}");
        let target = url.split('#').next().unwrap();
        let n = if target.starts_with('/') && !target.starts_with("//") {
            target.len()
        } else {
            0
        };
        assert_eq!(prefix, n as i64, "{url:?}");
        assert_eq!(
            &dst[..file as usize],
            format!("{}/index.html", url.trim_matches('/')).as_bytes(),
            "{url:?}"
        );
        let mut escaped = Vec::new();
        for &b in &bytes {
            let hex = b"0123456789ABCDEF";
            if b == b'/' {
                escaped.push(b)
            } else {
                escaped.extend([b'%', hex[(b >> 4) as usize], hex[(b & 15) as usize]]);
            }
        }
        let n = ffi::web_pages_redirect(&bytes, &mut dst).unwrap();
        assert_eq!(&dst[..n as usize], escaped, "{url:?}");
        let flag = next() % 2 == 0;
        let fragment = next() % 3 == 0;
        let replacement = if flag && !fragment {
            "if(parent===r)documentHead();"
        } else {
            ""
        };
        let n = ffi::web_pages_patch(flag, fragment, &bytes, &mut dst).unwrap();
        match replace_once(&url, "/*head.patch-end*/", replacement) {
            Ok(s) => assert_eq!(&dst[..n as usize], s.as_bytes(), "{url:?}"),
            Err(_) => assert_eq!(n, -3, "{url:?}"),
        }
        let host = match i % 9 {
            0 => "exact-path",
            1 => "patterns",
            _ => &url,
        };
        let want = match host {
            "exact-path" => 1,
            "patterns" => 0,
            _ => -3,
        };
        assert_eq!(
            ffi::web_pages_host(true, host.as_bytes()).unwrap(),
            want,
            "{host:?}"
        );
        let mut ids = [0; 3];
        let mut tmp = [0; 3];
        let j = url
            .char_indices()
            .nth(next() as usize % 10)
            .map_or(url.len(), |p| p.0);
        let ends = [0, j as u32, url.len() as u32, url.len() as u32];
        let rows = [&url[..j], &url[j..], ""];
        let mut expected = [0, 1, 2];
        expected.sort_by_key(|&k| rows[k]);
        let mut sorted = expected.to_vec();
        sorted.dedup_by_key(|k| rows[*k]);
        let n = ffi::web_pages_enumerate(&bytes, &ends, &mut ids, &mut tmp).unwrap();
        assert_eq!(
            &ids[..n as usize],
            sorted.iter().map(|&x| x as u32).collect::<Vec<_>>(),
            "{rows:?}"
        );
        let existing = next() as usize % 4;
        let n = ffi::web_pages_push(&bytes, &ends, existing as u32, &mut ids, &mut tmp).unwrap();
        let pos = (existing..3)
            .find(|&k| rows[..k].contains(&rows[k]))
            .unwrap_or(3);
        assert_eq!(n, (pos - existing) as i64, "{rows:?}");
    }
    println!(r#"{{"valid":{count},"invalid":{invalid}}}"#);
}

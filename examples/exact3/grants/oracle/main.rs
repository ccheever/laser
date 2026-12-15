include!(concat!(env!("GR_WORK"), "/native/grants.rs"));
use exact_grants as reference;
fn bench() {
    use std::hint::black_box;
    use std::time::Instant;
    let data: Vec<u8> = (0..4096).map(|x| (x * 13) as u8).collect();
    let mut out = [0u8; 32];
    let check = reference::sha256::sha256(&data);
    assert!(ffi::gr_sha256(&data, &mut out).unwrap());
    assert_eq!(out, check);
    println!("sha256_4096x4096 sample rust_ns k_ns");
    for i in 0..5 {
        let start = Instant::now();
        for _ in 0..4096 {
            black_box(reference::sha256::sha256(black_box(&data)));
        }
        let rust = start.elapsed().as_nanos();
        let start = Instant::now();
        for _ in 0..4096 {
            assert!(ffi::gr_sha256(black_box(&data), &mut out).unwrap());
            black_box(out);
        }
        let k = start.elapsed().as_nanos();
        assert_eq!(out, check);
        println!("{i} {rust} {k}");
    }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") {
        return bench();
    }
    unicode_domains();
    arbitrary_bytes();
    json_diagnostics();
    let mut seed = 0x36451u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let alphabet = b"aBd9---._!?";
    for i in 0..4096 {
        let mut s = String::from("_");
        for _ in 0..(i % 19) {
            s.push(alphabet[next() as usize % alphabet.len()] as char);
        }
        s.push_str(["._tcp", "._udp", "._TCP", ""][i % 4]);
        assert_eq!(
            ffi::gr_is_service_type(s.as_bytes()).unwrap(),
            reference::is_service_type(&s),
            "{s}"
        );
    }
    println!("4096 service types matched");
    for i in 0..4096 {
        let addr = std::net::Ipv4Addr::from(next());
        let host = match i % 6 {
            0 => format!("[::ffff:{addr}]"),
            1 => format!("[fd00:{:x}::1]", next() & 65535),
            2 => format!("{}.{}.LOCAL.", next(), next()),
            3 => format!("[{:x}::{}]", next() & 65535, addr),
            4 => format!("10.0.{}.{}", next() % 300, next() % 300),
            _ => addr.to_string(),
        };
        for dev in [true, false] {
            assert_eq!(
                ffi::gr_is_local_network(host.as_bytes(), dev).unwrap(),
                reference::is_local_network(&host, dev),
                "{host}"
            );
        }
        assert_eq!(
            ffi::gr_is_cloud_metadata(host.as_bytes()).unwrap(),
            reference::is_cloud_metadata(&host)
        );
    }
    println!("4096 hosts matched");
    let mut data = Vec::new();
    for _ in 0..1025 {
        let mut digest = [0; 32];
        let mut hex = [0; 64];
        assert!(ffi::gr_sha256(&data, &mut digest).unwrap());
        assert_eq!(digest, reference::sha256::sha256(&data));
        assert!(ffi::gr_hex_digest(&digest, &mut hex).unwrap());
        assert_eq!(
            hex.as_slice(),
            reference::sha256::hex_digest(&digest).as_bytes()
        );
        data.push(next() as u8);
    }
    println!("1025 digests and encodings matched");
    for i in 0..2048 {
        let mut path = [
            "c:/", r"\\?\d:\", "doc:/", "/", "home:/", "app:/", "bundle:/", "D:",
        ][i % 8]
            .to_string();
        for _ in 0..(next() % 6) {
            path.push_str(
                [
                    "a",
                    "ß",
                    "b💾",
                    "NUL",
                    "..",
                    "x:y",
                    "foo ",
                    "hello world",
                    "x\\y",
                    "雪",
                    "\n",
                    "",
                ][next() as usize % 12],
            );
            path.push('/');
        }
        let mut buf = [0; 1024];
        for norm in [true, false] {
            let result = ffi::gr_windows_path(path.as_bytes(), norm, &mut buf).unwrap();
            match reference::WindowsPath::parse(&path, norm) {
                Ok(w) => {
                    assert_eq!(result as usize, w.spelling().len(), "{path}");
                    assert_eq!(&buf[..result as usize], w.spelling().as_bytes());
                    for j in 0..=w.parts.len() {
                        assert_eq!(
                            ffi::gr_windows_prefix(
                                &buf[..result as usize],
                                u32::try_from(j).unwrap()
                            )
                            .unwrap() as usize,
                            w.prefix(j).len()
                        );
                    }
                }
                Err(e) => assert_eq!(
                    result >> 32,
                    match e.to_string().as_str() {
                        "not a native filesystem name" => 1,
                        "filesystem name too long" => 2,
                        "path must be a fully qualified local drive path" => 3,
                        "path escapes its drive root" => 4,
                        _ => panic!("{e}"),
                    },
                    "{path}"
                ),
            }
        }
        let n = ffi::gr_path(path.as_bytes(), &mut buf).unwrap();
        if let Some(p) = reference::PathPrefix::new(&path) {
            let mut dst = [0; 1024];
            let m = ffi::gr_display(&buf[..n as usize], &mut dst).unwrap();
            assert_eq!(&dst[..m as usize], p.to_string().as_bytes(), "{path}");
        } else {
            assert_eq!(n, u32::MAX, "{path}");
        }
    }
    println!("2048 paths matched");
    use reference::process::*;
    let mut tmp = [0; 1024];
    let mut req = [0; 1024];
    for _ in 0..512 {
        let mut spec = String::new();
        for _ in 0..10 {
            let line = [
                "process.spawn path:ssh",
                "process.spawn home:/",
                "env.read login:A",
                "env.read login:B",
                "secret.hold key",
                "secret.keep key",
                "process.spawn /usr",
                "secret.hold Bad",
                "env.read login:1",
                "env.read login:A extra",
                "process.spawn doc:/x",
                "process.spawn path:/",
                "process.spawn xyz",
                "secret.hold exact.presence.x",
            ][next() as usize % 14];
            assert_eq!(
                ffi::gr_process_line(line.as_bytes()).unwrap(),
                is_process_line(line)
            );
            let c = ffi::gr_validate(line.as_bytes(), &mut tmp).unwrap();
            match validate(line) {
                Ok(()) => assert_eq!(c, 0),
                Err(e) => {
                    let token = if c == 1 {
                        line
                    } else {
                        line.split_whitespace().nth(1).unwrap()
                    };
                    let n = ffi::gr_process_message(token.as_bytes(), c, &mut req).unwrap();
                    assert_eq!(&req[..n as usize], e.as_bytes());
                }
            }
            spec.push_str(line);
            spec.push('\n');
        }
        let mut query = |m, idx| {
            let v =
                ffi::gr_process(spec.as_bytes(), b"/usr/a", m, idx, &mut tmp, &mut req).unwrap();
            let p = (v >> 32) as usize;
            (v != 0).then(|| &spec[p..p + v as u32 as usize])
        };
        assert_eq!(query(0, 0), admitting(&spec, "/usr/a"));
        assert_eq!(query(1, 0).is_some(), spawns(&spec));
        for (m, vals) in [(2, login_variables(&spec)), (3, held_secrets(&spec))] {
            for i in 0..=vals.len() {
                assert_eq!(query(m, u32::try_from(i).unwrap()), vals.get(i).copied());
            }
        }
        let conflict = query(4, 0).map(|name| {
            let n = ffi::gr_process_message(name.as_bytes(), 9, &mut tmp).unwrap();
            String::from_utf8(tmp[..n as usize].to_vec()).unwrap()
        });
        assert_eq!(conflict, named_twice(&spec));
    }
    println!("512 process specs matched");
    for _ in 0..2048 {
        let mut tokens = vec![];
        for _ in 0..next() % 7 {
            tokens.push(
                [
                    "user-presence",
                    "biometry-any",
                    "device-credential",
                    "biometry-current-set",
                    "optional",
                    "apple.orWatch",
                    "apple.orCompanion",
                    "android.strongBox",
                    "apple.accessible=whenPasscodeSetThisDeviceOnly",
                    "apple.accessible=whenUnlockedThisDeviceOnly",
                    "other",
                ][next() as usize % 11],
            );
        }
        let v = ffi::gr_presence_words(tokens.join(" ").as_bytes(), &mut tmp).unwrap();
        match reference::presence_words(&tokens) {
            Ok(None) => assert_eq!(v, 0),
            Ok(Some(p)) => {
                assert_eq!(v >> 32, 0);
                let n = ffi::gr_line_words(v as u32, &mut req).unwrap();
                assert_eq!(&req[..n as usize], p.line_words().as_bytes());
                for w in reference::PLATFORM_WORDS {
                    assert_eq!(ffi::gr_has(v as u32, w.as_bytes()).unwrap(), p.has(w));
                }
                assert_eq!(
                    ffi::gr_may_use_biometry((v as u32) & 7).unwrap(),
                    p.policy.may_use_biometry()
                );
            }
            Err(e) => assert_eq!(&tmp[..(v >> 32) as usize], e.as_bytes()),
        }
    }
    println!("2048 presence sequences matched");
    for s in [
        "https://münchen.de",
        "https://01.2.3.4",
        "http://127.1",
        "http://[::ffff:1.2.3.4]",
        "https://api.example/only-v1?x=1",
        "https://..site.example",
        "http://[::]",
        "https://EXAMPLE.COM:0/",
        "ws://[fe80:0::5]/",
    ] {
        let v = ffi::gr_origin_of(s.as_bytes(), &mut tmp, &mut [0; 2048]).unwrap();
        match reference::origin_of(s) {
            Ok(o) => {
                assert_eq!(
                    v >> 48,
                    match o.scheme.as_str() {
                        "http" => 1,
                        "https" => 2,
                        "ws" => 3,
                        "wss" => 4,
                        _ => 5,
                    }
                );
                assert_eq!((v >> 32) as u16, o.port);
                assert_eq!(&tmp[..v as u32 as usize], o.host.as_bytes(), "{s}");
            }
            Err(_) => assert_eq!(v, 0),
        }
    }
    for source in [
        format!("https://%61{}", "a".repeat(4000)),
        format!("https://%61.{}test", "abc.".repeat(1024)),
        format!("htt\tps://{}test", "a.".repeat(2400)),
    ] {
        let expected = reference::origin_of(&source).unwrap();
        let mut dst = vec![0; source.len() * 2];
        let n = ffi::gr_origin_text(
            source.as_bytes(),
            &mut vec![0; dst.len()],
            &mut dst,
            &mut vec![0; source.len()],
        )
        .unwrap();
        assert_eq!(
            &dst[..n as usize],
            format!("{}://{}:{}", expected.scheme, expected.host, expected.port).as_bytes()
        );
    }
    println!("12 origins matched");
}

// Exercise the compiled implementation, independently of the table extractor.
// Compare both error text and successful origins, including mapped ACE input.
fn unicode_domains() {
    let mut host = [0; 8192];
    let mut dst = [0; 8192];
    let mut clean = [0; 8192];
    let mut bad = 0;
    let mut scalars = 0;
    let mut surrogates = 0;
    let mut labels = 0;
    let mut compare = |url: &str| {
        let expected =
            reference::origin_of(url).map(|o| format!("{}://{}:{}", o.scheme, o.host, o.port));
        let n = ffi::gr_origin_text(url.as_bytes(), &mut host, &mut dst, &mut clean).unwrap();
        let got = if n >> 32 == 0 {
            Ok(&dst[..n as usize])
        } else {
            Err(&dst[..(n >> 32) as usize])
        };
        if got
            != expected
                .as_ref()
                .map(|s| s.as_bytes())
                .map_err(|s| s.as_bytes())
        {
            bad += 1;
            if bad <= 30 {
                eprintln!(
                    "{url:?} Rust {expected:?} K {:?}",
                    got.map(String::from_utf8_lossy)
                        .map_err(String::from_utf8_lossy)
                );
            }
        }
    };
    for cp in 0..=0x10ffff {
        let Some(c) = char::from_u32(cp) else {
            // Rust str has no surrogate code points. Reject their UTF-8
            // byte spellings at the K boundary as well.
            let mut bytes = *b"https://xxx.test";
            bytes[8..11].copy_from_slice(&[
                0xed,
                0x80 | ((cp >> 6) & 63) as u8,
                0x80 | (cp & 63) as u8,
            ]);
            assert_eq!(
                ffi::gr_origin_text(&bytes, &mut [0; 64], &mut [0; 64], &mut [0; 64]).unwrap(),
                u64::MAX
            );
            surrogates += 1;
            continue;
        };
        compare(&format!("https://{c}.test"));
        compare(&format!("https://a{c}z.test"));
        if !c.is_ascii() {
            let payload = idna::punycode::encode(&[c]).unwrap();
            compare(&format!("https://xn--{payload}.test"));
            labels += 1;
        }
        scalars += 1;
    }
    // Cover bidi across label boundaries, joining, canonical order,
    // ignored characters, width folding and expansion around ACE markers.
    let parts = [
        "",
        "xn--",
        "XN--",
        "x\u{ad}n--",
        "ＸＮ－－",
        "a",
        "9a",
        "bcher-kva",
        "a-",
        "0",
        "١",
        "א",
        "ب",
        "क्",
        "Ａ",
        "é",
        "ᄀ",
        "ᅡ",
        "ᆨ",
        "ﬁ",
        "。",
        ".",
        "\u{301}",
        "\u{323}",
        "\u{ad}",
        "\u{200b}",
        "\u{200c}",
        "\u{200d}",
        "\u{fffd}",
    ];
    for a in parts {
        for b in parts {
            for c in parts {
                compare(&format!("https://{a}{b}{c}.test"));
                labels += 1;
            }
        }
    }
    for len in [999, 1000, 1001, 1999, 2000, 2001, 4096] {
        for prefix in ["\u{ad}", "ﬁ", "Ａ", "é", "\u{ad}xn--", ""] {
            compare(&format!("https://{prefix}{}.test", "a".repeat(len)));
            labels += 1;
        }
    }
    assert_eq!(bad, 0, "domain discrepancies");
    assert_eq!(scalars + surrogates, 0x110000);
    println!("{scalars} Unicode scalars in initial and medial position matched");
    println!("{surrogates} non-scalar refusals matched");
    println!("{labels} generated domain labels matched");
}

// Replace, insert and truncate around every byte boundary of these ASCII
// documents. Compare diagnostics verbatim, including the byte column.
fn json_diagnostics() {
    let mut dst = [0u8; 2048];
    let mut count = 0;
    for doc in [
        r#"{"version":1,"app":[{"cap":"env.read","name":"X"}]}"#,
        r#"{"v":[true,false,null,1.1e-5,{},[12],"\u00ad"]}"#,
        "{\n\"v\":\"a\\n\"\n}",
    ] {
        for pos in 0..=doc.len() {
            for ch in "{}][:,t0efnx\\\"\t\n\r +-.u".chars() {
                for end in [pos, (pos + 1).min(doc.len()), doc.len()] {
                    let s = format!("{}{ch}{}", &doc[..pos], &doc[end..]);
                    let n = ffi::gr_policy_labels(
                        s.as_bytes(),
                        &mut [0; 4096],
                        &mut [0; 2048],
                        &mut [0; 2048],
                        &mut [0; 2048],
                        &mut dst,
                    )
                    .unwrap()
                        >> 32;
                    let expected = reference::policy::AppGrantPolicy::parse_json(&s).err();
                    let got = (n != 0).then(|| std::str::from_utf8(&dst[..n as usize]).unwrap());
                    assert_eq!(got, expected.as_deref(), "{s:?}");
                    count += 1;
                }
            }
        }
    }
    println!("{count} JSON syntax comparisons matched");
}

// Include arbitrary bytes before the str-only APIs. Compare the position
// and size of the malformed sequence, including truncated terminal scalars.
fn arbitrary_bytes() {
    let mut state = 0x3a801db6_u64;
    let mut buf = [0u8; 129];
    let mut count = 0;
    for i in 0..1_000_000usize {
        let len = match i % 16 {
            0..=4 => [0, 1, 55, 56, 64][i % 16],
            _ => 1 + i % buf.len(),
        };
        let bytes = &mut buf[..len];
        for b in bytes.iter_mut() {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            *b = (state >> 24) as u8;
        }
        if !bytes.is_empty() {
            let pos = (i / 256) % len;
            bytes[..pos].fill(b'a');
            bytes[pos] = i as u8;
        }
        let valid = std::str::from_utf8(bytes)
            .map(|_| len as u64)
            .unwrap_or_else(|e| {
                e.valid_up_to() as u64 | ((e.error_len().unwrap_or(0) as u64) << 32)
            });
        assert_eq!(
            ffi::base_validate(bytes).unwrap(),
            valid,
            "case {i} {bytes:?}"
        );
        let mut digest = [0; 32];
        assert!(ffi::gr_sha256(bytes, &mut digest).unwrap());
        assert_eq!(
            digest,
            reference::sha256::sha256(bytes),
            "case {i} {bytes:?}"
        );
        count += 1;
    }
    println!("{count} UTF-8 and SHA byte sequences matched");
}

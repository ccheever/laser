// Supplemental grammar stress. The private reference functions are
// included verbatim. Decision fragments call fixture providers.
include!(env!("LEAVES"));
include!(env!("BINDINGS"));

mod decisions;
mod forward;
mod ownership;
#[allow(unreachable_code, unused_variables, clashing_extern_declarations)]
mod forward_bindings {
    include!(env!("FORWARD_BINDINGS"));
}
mod publication;
mod table;

mod width {
    use crate::ffi as k;
    include!(env!("WIDTH"));
}

fn skip(name: &str) -> bool {
    static SKIP: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    if SKIP.get_or_init(|| std::env::var("PAGES_SKIP").unwrap_or_default()) == name {
        eprintln!("skipping {name}");
        return true;
    }
    false
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("forward") {
        println!("{}", serde_json::to_string(&forward::run()).unwrap());
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("ownership") {
        for i in 0..512 {
            ownership::reason(i, "x\\\"\\n文🦀");
            decisions::batch(i);
        }
        println!("512 reasons and route batches passed");
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("decisions") {
        println!("{:?}", decisions::run());
        return;
    }
    let max = u32::MAX as usize;
    assert_eq!(width::grow(max / 2 + 1), u32::MAX as usize);
    let docs = ["/é", "/é文", "/é", "/x?a"].map(|s| (s.to_string(), String::new()));
    for cold in [false, true] {
        for independent in [false, true] {
            let input = b"[{}]".to_vec();
            let (bytes, ends) = width::pack(docs.iter().map(|x| x.0.as_str())).unwrap();
            let mut reference = [0; 1024];
            let n =
                ffi::web_pages_prepend(&input, &bytes, &ends, 9, cold, independent, &mut reference)
                    .unwrap();
            for bound in [1, 140, 280, 4096] {
                assert_eq!(
                    width::prepend(input.clone(), &docs, 9, cold, independent, bound),
                    reference[..n as usize]
                );
            }
        }
    }
    for chunk in [1, 2, 3, 4, 7, 32] {
        let seen = ["/é", "/é文"].map(String::from);
        assert_eq!(width::wide_entry(&seen, "/é", [2, 2], chunk), 0);
        assert_eq!(width::wide_entry(&seen, "/a", [2, 2], chunk), -1);
        assert_eq!(width::wide_entry(&seen, "/a", [2, 3], chunk), 1);
        let data = [
            "é", "é文", "é", "", "é🦀", "é文", "a", "a\0", "aa", "文", "🦀", "",
        ];
        let (bytes, ends) = width::ranked(&data, chunk);
        let unpack = |i: usize| &bytes[ends[i] as usize..ends[i + 1] as usize];
        for i in 0..data.len() {
            for j in 0..data.len() {
                assert_eq!(unpack(i).cmp(unpack(j)), data[i].cmp(data[j]));
            }
        }
        let old = ["/x", "/é/1", "/a", "/x", "/y"].map(String::from);
        assert_eq!(
            width::lost(
                &old,
                &["/y".into()],
                &["/a".into()],
                &["/é/:id".into()],
                Some(chunk)
            ),
            [0, 3]
        );
    }
    assert_eq!(
        width::pack(["a", "", "é"].into_iter()).unwrap().1,
        [0, 1, 1, 3]
    );
    if std::env::args().nth(1).as_deref() == Some("probe") {
        for i in 0..64 {
            publication::compare(i, "a");
            publication::entries(i, "x");
            table::compare(i, "a", &mut [0; 2048]);
        }
        return;
    }
    let forwarding = serde_json::to_string(&forward::run()).unwrap();
    let decisions = serde_json::to_string(&decisions::run()).unwrap();
    let unicode = table::unicode();
    let mut accepted = 0;
    let mut refused = 0;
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
    let mut reason_cases = 0;
    let mut settlements = 0;
    let mut builder = exact_plan::builder::PlanBuilder::new(0, 0);
    builder.route("home", "/", None, false, false);
    let marker = builder.str(exact_plan::STATIC_PAGES);
    let other = builder.str("@other");
    let mut plan = builder.plan().clone();
    let mut lists = 0;
    for i in 0..1_062_500 {
        let mut url = String::new();
        for _ in 0..next() % 10 {
            url.push_str(parts[next() as usize % parts.len()]);
        }
        ownership::reason(i, &url);
        reason_cases += 1;
        decisions::batch(i);
        settlements += 1;
        let mut bytes = url.as_bytes().to_vec();
        if i % 17 == 0 {
            bytes.push(0xff);
        }
        let mut data = vec![6, 2, 0, 0, 0, 2, 0, 0, 0, 0, 2];
        data.extend((bytes.len() as u32).to_le_bytes());
        data.extend(&bytes);
        match i % 12 {
            0 => data[0] = (i / 12) as u8,
            1 => data.truncate((i / 12) % data.len()),
            2 => data.push(0),
            3 => data[5] = (i / 12) as u8,
            4 => data[6..10].fill(255),
            5 => data[1..5].fill(255),
            6 => {
                data.truncate(5);
                data[1] = 0;
            }
            7 => data[10] = 3,
            _ => (),
        }
        plan.routes[0].pages = if i % 19 == 0 { other } else { marker };
        plan.routes[0].pages_args = exact_plan::Bytes {
            offset: 0,
            len: data.len() as u32,
        };
        plan.data = data.into();
        let route = &plan.routes[0];
        let expected = plan.route_static_pages(route);
        let mut spans = [0u64; 2];
        let result =
            ffi::web_pages_segments(plan.str(route.pages).as_bytes(), &plan.data, &mut spans)
                .unwrap();
        if let Some(words) = expected {
            assert_eq!(result, words.len() as i64, "{i}");
            for (span, word) in spans.iter().zip(words) {
                let at = *span as u32 as usize;
                assert_eq!(
                    &plan.data[at..at + (*span >> 32) as usize],
                    word.as_bytes(),
                    "{i}"
                );
            }
            lists += 1;
        } else {
            assert_eq!(result, -2, "{i}");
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
            assert_eq!(
                ffi::web_pages_request(false, b"", b"", &bytes, &mut dst).unwrap(),
                -2
            );
            assert_eq!(
                ffi::web_pages_answer(&bytes, &mut [0], &mut dst).unwrap(),
                -2
            );
            assert_eq!(
                ffi::web_pages_row(0, &bytes, b"x", false, &mut dst).unwrap(),
                -2
            );
            continue;
        }
        count += 1;
        if publication::compare(i, &url) {
            accepted += 1;
        } else {
            refused += 1;
        }
        publication::entries(i, &url);
        table::compare(i, &url, &mut [0; 2048]);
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
        wire(&url, i as u32, flag, &escaped, &mut dst);
        let mut ids = [0; 3];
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
        let n = ffi::web_pages_enumerate(&bytes, &ends, &mut ids).unwrap();
        assert_eq!(
            &ids[..n as usize],
            sorted.iter().map(|&x| x as u32).collect::<Vec<_>>(),
            "{rows:?}"
        );
        let mut winners = expected.to_vec();
        winners.reverse();
        winners.dedup_by_key(|&mut k| rows[k]);
        winners.reverse();
        let m = ffi::web_pages_winners(&bytes, &ends, &mut ids).unwrap();
        assert_eq!(
            &ids[..m as usize],
            winners.iter().map(|&v| v as u32).collect::<Vec<_>>(),
            "{rows:?}"
        );
        let existing = next() as usize % 4;
        let n = ffi::web_pages_push(&bytes, &ends, existing as u32).unwrap();
        let pos = (existing..3)
            .find(|&k| rows[..k].contains(&rows[k]))
            .unwrap_or(3);
        assert_eq!(n, (pos - existing) as i64, "{rows:?}");
    }
    let absent = count + invalid - lists;
    println!(
        r#"{{"native_substitution_refused":{forwarding},"reason_cases":{reason_cases},"settlements":{settlements},"valid":{count},"invalid":{invalid},"lists":{lists},"absent":{absent},"decisions":{decisions},"unicode":{unicode},"maps_ok":{accepted},"maps_refused":{refused}}}"#
    );
}

fn wire(url: &str, i: u32, path: bool, escaped: &[u8], dst: &mut [u8]) {
    use serde_json::{json, to_vec};
    let raw = url.as_bytes();
    let request = if path {
        json!({"op":"path","name":"n","table":{},"arg":[url]})
    } else {
        json!({"arg":url,"op":"canonical"})
    };
    let n = ffi::web_pages_request(path, b"{}", b"n", raw, dst).unwrap();
    assert_eq!(&dst[..n as usize], to_vec(&request).unwrap(), "{url:?}");
    let error = i % 3 == 0;
    let answer = if error {
        to_vec(&json!({"code":"route-unknown","message":url})).unwrap()
    } else {
        to_vec(url).unwrap()
    };
    let mut kind = [99];
    let n = ffi::web_pages_answer(&answer, &mut kind, dst).unwrap();
    assert_eq!(
        (kind[0], &dst[..n as usize]),
        (error as u32, raw),
        "{answer:?}"
    );
    let tag = i % 4;
    let expected = match tag {
        0 => json!({"document":"x","url":url}),
        1 => {
            json!({"document":"x","pattern":std::str::from_utf8(escaped).unwrap(),"redirect":url,"status":308})
        }
        _ => json!({"document":"x","head_path":tag==3 && path && !url.contains('?'),"url":url}),
    };
    let n = ffi::web_pages_row(tag, raw, b"x", path, dst).unwrap();
    assert_eq!(&dst[..n as usize], to_vec(&expected).unwrap(), "{url:?}");
    let n = ffi::web_pages_external(raw, b"bad", dst).unwrap();
    assert_eq!(
        &dst[..n as usize],
        format!("Route {url} bad").as_bytes(),
        "{url:?}"
    );
    assert_eq!(
        ffi::web_pages_literal(path, raw).unwrap(),
        !path && !url.contains(':'),
        "{url:?}"
    );
    assert_eq!(
        ffi::web_pages_path_head(false, false, !path, raw).unwrap(),
        path && !url.contains('?'),
        "{url:?}"
    );
    let data = [raw, b"/?x"].concat();
    let ends = [0, raw.len() as u32, data.len() as u32];
    let first = u64::from(i);
    let n = ffi::web_pages_prepend(b"[0]", &data, &ends, first, path, true, dst).unwrap();
    let expected = json!([
        {"document":format!("head/{}.html",first+1),"url":"/?x","head_path":false},
        {"document":format!("head/{first}.html"),"url":url,"head_path":path && !url.contains('?')},
        0
    ]);
    assert_eq!(&dst[..n as usize], to_vec(&expected).unwrap(), "{url:?}");
    let mut ids = [0; 3];
    let n = ffi::web_pages_destinations(raw, path, raw, &[0, raw.len() as u32], &mut ids).unwrap();
    assert_eq!(n, 1 + path as i64, "{url:?}");
    assert_eq!(ids[path as usize], 1, "{url:?}");
    let flags = [if path { 1 } else { 3 }];
    let table = [raw, raw].concat();
    let offsets = [0, raw.len() as u32, table.len() as u32];
    assert_eq!(
        ffi::web_pages_status_map(&table, &offsets, &flags, &mut ids).unwrap(),
        0,
        "{url:?}"
    );
    assert_eq!(ids[0], path as u32, "{url:?}");
    let mut dropped = [99];
    let missing = ffi::web_pages_continuity(&table, &offsets, 1, 2, &mut dropped).unwrap();
    assert_eq!(missing, 0, "{url:?}");
    let mut seen = [0u8; 256];
    let mut owner = [0, 1];
    let mut ends = [0, 0];
    assert_eq!(
        ffi::web_pages_admit(raw, &mut seen, &mut ends, &mut owner, &mut [0; 3]).unwrap(),
        1,
        "{url:?}"
    );
    assert_eq!((&seen[..ends[1] as usize], owner), (raw, [1, 1]), "{url:?}");
    assert_eq!(
        ffi::web_pages_entry(raw, &ends, raw, 1, 1).unwrap(),
        0,
        "{url:?}"
    );
}

fn b(s: &[u8]) -> String {
    let bytes: String = s.iter().map(|c| format!("\\x{c:02x}")).collect();
    format!("b\"{bytes}\"")
}
fn case(name: &str, expr: String) {
    println!("@export_abi\npub fn test_{name}() -> bool:\n  facets no_gc, fuel\n  return {expr}\n");
}
use exact_builtins_parity::*;
fn main() {
    more();
    codec();
    for (i, (title, text, url, png)) in [
        (
            Some("Chart"),
            Some("Snapshot"),
            Some("https://example.com/chart"),
            Some([b"\x89PNG\r\n\x1a\n".as_slice(), &[0; 16]].concat()),
        ),
        (None, None, None, None),
        (None, None, None, Some(b"not-a-png".to_vec())),
        (None, Some("x"), Some(""), Some(vec![])),
        (None, None, Some("HTTP://東京"), None),
        (None, None, None, Some(vec![0])),
        (Some("alone"), None, None, None),
        (None, None, None, Some(b"\x89PNG\r\n\x1a\n".to_vec())),
        (None, None, None, Some(b"\x89PNG\r\n\x1a".to_vec())),
    ]
    .into_iter()
    .enumerate()
    {
        let p = SharePayload {
            title: title.map(Into::into),
            text: text.map(Into::into),
            url: url.map(Into::into),
            png_bytes: png,
        };
        let code = match validate_share_payload(&p) {
            Ok(()) => 0,
            Err(ShareError::EmptyPayload) => 1,
            Err(ShareError::UnsafeUrl(s)) => {
                assert_eq!(Some(s.as_str()), url);
                2
            }
            Err(ShareError::InvalidPngSignature) => 3,
        };
        let mask = url.is_some() as u32 + 2 * p.png_bytes.is_some() as u32;
        case(
            &format!("bi_share{i}"),
            format!(
                "bi_share(title: {}, text: {}, url: {}, png: {}, mask: {mask})=={code}",
                b(title.unwrap_or("").as_bytes()),
                b(text.unwrap_or("").as_bytes()),
                b(url.unwrap_or("").as_bytes()),
                b(p.png_bytes.as_deref().unwrap_or_default())
            ),
        );
    }
}

fn more() {
    use std::collections::BTreeSet;
    let mut seed = 71u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let mut urls = [
        "https://example.com/docs",
        "javascript:alert(1)",
        "custom://foo",
        "https://example.com",
        "https://exact.dev",
        "file:x",
        "DATA:a",
        "VBScript:a",
        "",
        ":x",
        "https:",
        "bad scheme:o",
        "HtTpS://a:B",
        "MAILTO:m",
        "a+b-c.0:x",
        "a💚:x",
        "a9:x",
        "a::x",
    ]
    .map(String::from)
    .to_vec();
    for _ in 0..12 {
        urls.push(format!("{}:{}", random() % 7, random()));
    }
    for (i, u) in urls.iter().enumerate() {
        let mut grants = BTreeSet::from(["https".to_string()]);
        if i == 0 || i >= 5 {
            grants.insert("mailto".into());
        }
        if i >= 5 {
            grants.extend(
                ["file", "data", "vbscript", "", "a+b-c.0", "1", "5", "a9"].map(String::from),
            );
        }
        let mut bytes = vec![];
        let mut ends = String::new();
        for (j, s) in grants.iter().enumerate() {
            bytes.extend(s.as_bytes());
            ends += &format!("  ends[{j}]={}\n", bytes.len());
        }
        let mut calls = 0;
        let ok = i != 3;
        let r = dispatch_open_url(u, &grants, |url| {
            assert_eq!(url, u);
            calls += 1;
            if ok {
                Ok(())
            } else {
                Err("ActivityNotFoundException".into())
            }
        });
        let (code, lower) = match r {
            Ok(()) => (0, String::new()),
            Err(OpenUrlError::InvalidUrl(s)) => {
                assert_eq!(s, *u);
                (1, String::new())
            }
            Err(OpenUrlError::SchemeNotGranted(s)) => (2, s),
            Err(OpenUrlError::NoHandler(s)) => {
                assert_eq!(s, "ActivityNotFoundException");
                (3, String::new())
            }
        };
        println!(
            "@export_abi\npub fn test_bi_url{i}() -> bool:\n  facets no_gc, fuel\n  var ends: FixedArray[u32,{}]=fixed_new()\n{ends}  var dst: FixedArray[u8,128]=fixed_new()\n  let v=bi_open(raw: {},grants: {},ends: ends.as_slice(),edit lower: dst.as_mut_slice())\n  if as_u32(v)==0: return {calls}==1 and bi_complete({ok})=={code}\n  return {calls}==0 and as_u32(v)=={code} and base_compare(a: dst.as_slice().take(as_u32(v>>32)),b: {})==0",
            grants.len(),
            b(u.as_bytes()),
            b(&bytes),
            b(lower.as_bytes())
        );
    }
    use WakeLockBackend::*;
    for (i, (backend, label)) in [
        (AppleIdleTimer, "apple-idle-timer"),
        (AndroidKeepScreenOn, "android-keep-screen-on"),
        (WebScreenWakeLock, "web-screen-wake-lock"),
        (WindowsExecutionState, "windows-execution-state"),
        (LinuxXdgInhibitPortal, "linux-xdg-inhibit-portal"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut session = WakeLockSession::new(backend);
        println!(
            "@export_abi\npub fn test_bi_session{i}() -> bool:\n  facets no_gc, fuel\n  var state: FixedArray[u64,48]=fixed_new()\n  var dst: FixedArray[u8,32]=fixed_new()\n  let n=bi_backend(tag: {i},edit dst: dst.as_mut_slice())\n  if base_compare(a: dst.as_slice().take(n),b: {})!=0: return false",
            b(label.as_bytes())
        );
        let mut ops = vec![(0, i as u64), (1, 0), (3, 0), (3, 0), (4, 1)];
        if i != 3 {
            ops.extend([(4, 1), (4, 2)]);
            for _ in 0..12 {
                let x = random();
                ops.push((3 + (x % 2), u64::from((x >> 8) % 9)));
            }
        }
        ops.extend([(5, 0), (4, 2), (3, 0), (1, 0)]);
        for (op, arg) in ops {
            let r = match op {
                0 => 1,
                1 => session.backend() as u64,
                3 => session.acquire().unwrap_or(0),
                4 => session.release(arg) as u64,
                _ => {
                    session.destroy();
                    1
                }
            };
            println!(
                "  if bi_wake(edit state: state.as_mut_slice(),op: {op},arg: {arg})!={r}: return false\n  if bi_wake(edit state: state.as_mut_slice(),op: 2,arg: 0)!={}: return false",
                session.is_os_lock_active() as u32
            );
        }
        println!("  return true");
    }
}

fn codec() {
    let deep = format!("{{\"extra\":{}0{}}}", "[".repeat(130), "]".repeat(130));
    let wires = [
        r#"{"text":"Hi \"世界\"","png_bytes":[0,10,128,255],"title":null,"url":"a://b"}"#,
        r#"{"title":"\ud83d\udca1\n","text":"","url":null,"png_bytes":[]}"#,
        r#"{}"#,
        r#"{"url":null,"url":""}"#,
        r#"{"png_bytes":[256]}"#,
        r#"{"title":5}"#,
        "[null,null,null,null]",
        r#"["a","b","c",[1,2,255]]"#,
        "[null,null,null]",
        "[null,null,null,null,null]",
        r#"{"t'itle":"663\uD800"}"#,
        r#"{"title":"663\uD800"}"#,
        &deep,
    ];
    for (i, wire) in wires.into_iter().enumerate() {
        println!(
            "@export_abi\npub fn test_bi_codec{i}() -> bool:\n  facets no_gc, fuel\n  var spans: FixedArray[u32,8]=fixed_new()\n  var buf: FixedArray[u8,256]=fixed_new()\n  let mask=bi_unpack(s: {},edit spans: spans.as_mut_slice(),edit dst: buf.as_mut_slice())",
            b(wire.as_bytes())
        );
        let Ok(p) = serde_json::from_str::<SharePayload>(wire) else {
            println!("  return mask==4294967295");
            continue;
        };
        let canonical = serde_json::to_vec(&p).unwrap();
        println!(
            "  var dst: FixedArray[u8,256]=fixed_new()\n  let s=buf.as_slice()\n  let n=bi_pack(title: s.tail(spans[0]).take(spans[1]),text: s.tail(spans[2]).take(spans[3]),url: s.tail(spans[4]).take(spans[5]),png: s.tail(spans[6]).take(spans[7]),mask: mask,edit dst: dst.as_mut_slice())\n  return n=={} and bi_equal(a: dst.as_slice().take(n),b: {})",
            canonical.len(),
            b(&canonical)
        );
    }
    use WakeLockBackend::*;
    for (i, backend) in [
        AppleIdleTimer,
        AndroidKeepScreenOn,
        WebScreenWakeLock,
        WindowsExecutionState,
        LinuxXdgInhibitPortal,
    ]
    .into_iter()
    .enumerate()
    {
        let label = serde_json::to_string(&backend).unwrap();
        case(
            &format!("bi_backend{i}"),
            format!(
                "bi_parse_backend({})=={i}",
                b(label.trim_matches('"').as_bytes())
            ),
        );
    }
    println!(
        "@export_abi\npub fn test_bi_short() -> bool:\n  facets no_gc, fuel\n  var state: FixedArray[u64,5]=fixed_new()\n  if bi_wake(edit state: state.as_mut_slice(),op: 0,arg: 0)!=1: return false\n  if bi_wake(edit state: state.as_mut_slice().take_mut(4),op: 3,arg: 0)!=0: return false\n  if not bi_grow(state.as_slice().take(4)): return false\n  if bi_wake(edit state: state.as_mut_slice(),op: 3,arg: 0)!=1: return false\n  let _=bi_wake(edit state: state.as_mut_slice(),op: 5,arg: 0)\n  return not bi_grow(state.as_slice())"
    );
}

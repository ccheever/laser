use reference::{ChunkCapabilities, CspError, DocumentCspPolicy};
use serde_json::json;

fn emit(op: &str, data: &[u8], rows: &[u32], flags: &[u32], rc: i64, text: &str, index: &[u32]) {
    let store: String = data.iter().map(|b| format!("{b:02x}")).collect();
    println!("{}", json!([op, store, rows, flags, rc, text, index]));
}

fn csp(
    op: &str,
    policy: &DocumentCspPolicy,
    answer: Result<String, CspError>,
) -> Result<String, CspError> {
    let mut store = Vec::new();
    let mut rows = Vec::new();
    for word in policy
        .inline_script_digests
        .iter()
        .chain(policy.inline_style_digests)
        .chain(policy.frame_origins)
    {
        rows.extend([store.len() as u32, word.len() as u32]);
        store.extend(word.as_bytes());
    }
    let flags = [
        policy.inline_script_digests.len() as u32,
        policy.inline_style_digests.len() as u32,
        policy.allow_self_scripts as u32,
        policy.caps.links_wasm as u32,
        policy.caps.links_verified_workers as u32,
    ];
    let rc = match &answer {
        Ok(v) => v.len() as i64,
        Err(CspError::InvalidDigest) => -4,
        Err(CspError::InvalidFrameOrigin) => -5,
    };
    emit(
        op,
        &store,
        &rows,
        &flags,
        rc,
        answer.as_deref().unwrap_or(""),
        &[],
    );
    answer
}

fn build_document_csp(h: &[&str], caps: ChunkCapabilities) -> Result<String, CspError> {
    csp(
        "base",
        &DocumentCspPolicy {
            inline_script_digests: h,
            caps,
            ..Default::default()
        },
        reference::build_document_csp(h, caps),
    )
}
fn build_document_csp_with_connect(
    h: &[&str],
    caps: ChunkCapabilities,
    origins: &[&str],
) -> Result<String, CspError> {
    csp(
        "connect",
        &DocumentCspPolicy {
            inline_script_digests: h,
            frame_origins: origins,
            caps,
            ..Default::default()
        },
        reference::build_document_csp_with_connect(h, caps, origins),
    )
}
fn build_document_csp_v2(p: &DocumentCspPolicy) -> Result<String, CspError> {
    csp("v2", p, reference::build_document_csp_v2(p))
}
fn hashes(data: &[u8]) {
    for (name, answer) in [
        ("url", reference::digest(data)),
        ("inline", reference::inline_digest(data)),
    ] {
        emit(name, data, &[], &[], answer.len() as i64, &answer, &[]);
    }
}
fn main() {
    harvested();
    documents();
    let hash = reference::inline_digest(b"abc");
    let h = hash.as_str();
    let _ = build_document_csp(&[], Default::default());
    let _ = build_document_csp_with_connect(&[], Default::default(), &[]);
    for n in [0, 1, 31, 32, 55, 56, 63, 64, 65, 119, 120, 128] {
        hashes(&(0..n).map(|i| (i * 77) as u8).collect::<Vec<_>>());
    }
    for flags in 0..8 {
        let caps = ChunkCapabilities {
            links_wasm: flags & 1 != 0,
            links_verified_workers: flags & 2 != 0,
        };
        let _ = build_document_csp(&[h, h], caps);
        let _ = build_document_csp_v2(&DocumentCspPolicy {
            caps,
            allow_self_scripts: flags & 4 != 0,
            ..Default::default()
        });
        let _ = build_document_csp_v2(&DocumentCspPolicy {
            caps,
            allow_self_scripts: flags & 4 != 0,
            inline_script_digests: &[h, h],
            inline_style_digests: &[h, h],
            frame_origins: &["https://a", "https://a"],
        });
    }
    let _ = build_document_csp_with_connect(&[h], Default::default(), &[]);
    let origins = ["ws://z", "ws://a", "ws://z", "ws://b", "ws://a", "ws://ab", "ws://b", "ws://c"];
    for n in 2..=origins.len() {
        let _ = build_document_csp_with_connect(&[h], Default::default(), &origins[..n]);
    }
    for origin in [
        "ws://",
        "wss://",
        "https://",
        "http://",
        "x",
        "ws://x",
        "http://a",
        "wss://a",
        "https://é",
        "ws://x!",
    ] {
        let _ = build_document_csp_with_connect(&[h], Default::default(), &[origin]);
    }
    for b in [0, 9, 10, 31, 32, 34, 35, 39, 42, 47, 59, 63, 92, 127] {
        let _ = build_document_csp_with_connect(
            &[h],
            Default::default(),
            &[&format!("https://a{}b", char::from(b))],
        );
    }
    for host in [
        "A-Z.0-9.a-z",
        "a:",
        "a:0",
        "a:9",
        "a:00000",
        "a:65535",
        "a:65536",
        "a:000000",
        "a:+1",
        "a:12/",
        "a:1:2",
        "a..b",
        ".a",
        "a.",
        "a.:1",
        ":1",
        "a@b",
        "a_b",
        "é",
        &"a".repeat(255),
        &"a".repeat(256),
    ] {
        let _ = build_document_csp_v2(&DocumentCspPolicy {
            frame_origins: &[&format!("https://{host}")],
            ..Default::default()
        });
    }
    for invalid in [
        h[..43].to_string(),
        format!("{h}="),
        format!("{}A", &h[..43]),
        format!("{}==", &h[..42]),
        format!("{}!", &h[..43]),
        format!("{}?=", &h[..42]),
    ] {
        let _ = build_document_csp_v2(&DocumentCspPolicy {
            inline_script_digests: &[&invalid],
            frame_origins: &["x"],
            ..Default::default()
        });
    }
}

use policy::ImportMap;
use std::collections::BTreeMap;
fn record_error(message: &str) -> i64 {
    match message {
        "A comment is not closed" => -6,
        "A tag is not closed" => -7,
        "An element is not closed" => -8,
        s if s.starts_with("The policy of ") => -4,
        s if s.contains("utf-8") => -2,
        _ => panic!("{message}"),
    }
}

fn inline_scripts(html: &str) -> Result<Vec<&str>, String> {
    let answer = policy::inline_scripts(html);
    match &answer {
        Ok(v) => {
            let mut offsets = Vec::new();
            for s in v {
                offsets.extend([
                    (s.as_ptr() as usize - html.as_ptr() as usize) as u32,
                    s.len() as u32,
                ]);
            }
            emit(
                "scan",
                html.as_bytes(),
                &[],
                &[],
                v.len() as i64,
                "",
                &offsets,
            );
        }
        Err(msg) => emit(
            "scan",
            html.as_bytes(),
            &[],
            &[],
            record_error(msg),
            msg,
            &[],
        ),
    }
    answer
}

fn inline_digest(bytes: &[u8]) -> String {
    hashes(bytes);
    reference::inline_digest(bytes)
}

fn policies(
    documents: &[String],
    files: &BTreeMap<String, Vec<u8>>,
    map: &ImportMap,
    verified: bool,
    wasm: bool,
) -> Result<serde_json::Value, String> {
    let answer = policy::policies(documents, files, map, verified, wasm);
    let mut store = Vec::new();
    let mut rows = Vec::new();
    let mut index = Vec::new();
    let mut entries = BTreeMap::new();
    let mut data = String::new();
    for (i, key) in documents.iter().enumerate() {
        let html = &files[key];
        rows.extend([store.len() as u32, key.len() as u32]);
        store.extend(key.as_bytes());
        rows.extend([store.len() as u32, html.len() as u32]);
        store.extend(html);
        if let Some((r, h)) = map.get(key) {
            rows.extend([
                1,
                r.start as u32,
                r.end as u32,
                store.len() as u32,
                h.len() as u32,
            ]);
            store.extend(h.as_bytes());
        } else {
            rows.extend([0; 5]);
        }
        if let Ok(result) = &answer {
            let text = result[key].as_str().unwrap();
            entries.insert(key, [i as u32, data.len() as u32, text.len() as u32]);
            data.push_str(text);
        }
    }
    for value in entries.values() {
        index.extend(*value);
    }
    let flags = [verified as u32, wasm as u32];
    match &answer {
        Ok(v) => emit(
            "docs",
            &store,
            &rows,
            &flags,
            v.as_object().unwrap().len() as i64,
            &data,
            &index,
        ),
        Err(msg) => emit("docs", &store, &rows, &flags, record_error(msg), msg, &[]),
    }
    answer
}

fn documents() {
    for name in [
        "script", "style", "textarea", "title", "noscript", "iframe", "xmp", "noembed", "div",
    ] {
        let _ = inline_scripts(&format!("<{name}>a<x></y><script>1</script></{name}>"));
    }
    for attrs in [
        "",
        " TYPE=module",
        " src",
        " src=x",
        " type",
        " type=",
        " type=''",
        " type='text/javascript'",
        " type=module type=x",
        " type=module src",
        " TYPE=IMPORTMAP",
        "\u{2003}type=module",
        " type=x type=module",
        " title='>'",
        " type=\"'module'\"",
    ] {
        let _ = inline_scripts(&format!("<SCRIPT{attrs}>é</sCrIpT>"));
    }
    for html in [
        "",
        "a<",
        "<1 <É",
        "<!---->",
        "<!-->",
        "<script></script>",
        "<script></scriptx>",
        "<p foo='>",
        "<script></",
        "<script>aa</X</SCRIPT>",
        "<A a>1<Z>",
    ] {
        let _ = inline_scripts(html);
    }
    let h = reference::inline_digest(b"shared");
    let file = String::from("a.html");
    let other = String::from("z.html");
    let mut files = BTreeMap::from([(other.clone(), b"<script>z</script>".to_vec())]);
    let _ = policies(&[], &files, &ImportMap::new(), false, false);
    let docs = ["z", "a", "zz", "b", "b", "a", "", "é"].map(str::to_string);
    let sorted = docs.iter().map(|k| (k.clone(), format!("<script>{k}</script>").into_bytes())).collect();
    for n in 1..=docs.len() {
        let _ = policies(&docs[..n], &sorted, &ImportMap::new(), false, false);
    }
    for (bytes, start, end, digest) in [
        (
            &b"<script>a</script>X<script>b</script>"[..],
            18,
            19,
            h.as_str(),
        ),
        (b"\xff", 0, 1, &h),
        (b"", 0, 0, "bad"),
        (b"<script>v</script>", 18, 0, &h),
        (b"<script>v</script>", 18, 18, &h),
        (b"<script>v</script>", 0, 0, &h),
        (b"<!--", 4, 5, &h),
        (b"abc", 3, 1, &h),
        (b"X<!--", 0, 1, "bad"),
        (b"X\xf0\x80", 0, 1, &h),
        (b"0123456789\xe2", 11, 11, &h),
        (b"X\xe2\x82Z", 0, 1, &h),
    ] {
        files.insert(file.clone(), bytes.to_vec());
        let map = ImportMap::from([(file.clone(), (start..end, digest.to_owned()))]);
        let _ = policies(
            &[other.clone(), file.clone(), other.clone()],
            &files,
            &map,
            true,
            true,
        );
    }
    for html in [
        &b""[..],
        b"\xff",
        b"<script>",
        b"<script>1</script><!--",
        b"<a",
        b"1234567890\xe1\x80a",
    ] {
        files.insert(file.clone(), html.to_vec());
        let _ = policies(
            std::slice::from_ref(&file),
            &files,
            &ImportMap::new(),
            false,
            false,
        );
    }
}

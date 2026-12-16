// Compose structured heads and documents using the same adapter as the suite.
fn compare_head(i: u64, seed: &mut u64, src: &str, bytes: &[u8]) {
    let mut imports = BTreeMap::new();
    for j in 0..next(seed) % 4 {
        let key = ["", "ß", "\0", "a", "é", "a\n", "</ScRipt>", src][next(seed) % 8];
        let url = ["", "/a", "/b", "/a", "\u{2028}", src][next(seed) % 6];
        imports.insert(key.into(), (url.into(), format!("{j}\"{src}")));
    }
    let origins = [
        "https://a", "https://x:65535", "https://x:65536", "http://localhost",
        "https://A.B", "", "https://a:0", "https://a.", "https://a:1", src,
    ];
    let cfg = sdui::stream::StreamingHeadConfig {
        import_map: imports,
        stream_script_src: format!("/\"&{src}"),
        inline_css: match next(seed) % 4 {
            0 => None,
            1 => Some(String::new()),
            2 => Some(format!("<!--</StYlE>{src}")),
            _ => Some(src.into()),
        },
        frame_origins: (0..next(seed) % 4)
            .map(|_| origins[next(seed) % origins.len()].into()).collect(),
    };
    assert_eq!(adapted::stream::sha256_b64(bytes), sdui::stream::sha256_b64(bytes),
               "digest {i} {bytes:?}");
    assert_eq!(adapted::stream::emit_streaming_document_head(&cfg),
               sdui::stream::emit_streaming_document_head(&cfg), "head {i} {cfg:?}");
    assert_eq!(adapted::stream::head_windows(&cfg, 512),
               sdui::stream::emit_streaming_document_head(&cfg), "head windows {i} {cfg:?}");
    // Fields longer than a window. URLs share a long prefix, so their order
    // and ties are decided in later windows.
    let prefix = "/".repeat(500 + next(seed) % 40);
    let mut imports = BTreeMap::new();
    for j in 0..next(seed) % 4 {
        let key = format!("{}{}", "k".repeat(next(seed) % 700), ["", "a", "é", src][next(seed) % 4]);
        let url = format!("{prefix}{}", ["", "a", "b", "\u{2028}", "<!--", src][next(seed) % 6]);
        imports.insert(key, (url, format!("{}{j}{src}", "-".repeat(next(seed) % 600))));
    }
    let long = sdui::stream::StreamingHeadConfig {
        import_map: imports,
        stream_script_src: format!("{}&\"{src}", "é".repeat(next(seed) % 400)),
        inline_css: match next(seed) % 3 {
            0 => None,
            1 => Some(format!("{}</style>{src}<!--", "a".repeat(505 + next(seed) % 16))),
            _ => Some(src.repeat(1 + next(seed) % 90)),
        },
        frame_origins: cfg.frame_origins.clone(),
    };
    assert_eq!(adapted::stream::head_windows(&long, 512),
               sdui::stream::emit_streaming_document_head(&long), "long head windows {i} {long:?}");
}

fn add_document(i: u64, seed: &mut u64, html: &str, src: &str,
                files: &mut BTreeMap<String, Vec<u8>>) {
    let mut page = String::new();
    if i % 31 != 0 {
        page.push_str(html);
    }
    let blocks = [
        "<script data-src>x</script>", "<script data-src='x'>y</script>",
        "<script\r>a</script>", "<script\x0b>b</script>",
        "<script>", "<script\t>", "<scriptx>", "<style\r>", "<script src='x'>",
        "<script type=\"application/json\">", "<script title='>'>", "<style>",
        "<script ", "</script>", "</style>", "<style\n>", "regions/a.js",
        "<script>a</script><script>b</script><script>a</script>", "</head>", src,
    ];
    for _ in 0..next(seed) % 12 {
        page.push_str(blocks[next(seed) % blocks.len()]);
    }
    let mut body = page.into_bytes();
    if i % 53 == 0 { body.push(0xff); }
    let key = format!("p/{i:08}-{}\"é.html", (i % 256) as u8 as char);
    assert!(files.insert(key, body).is_none());
}

fn compare_batch(i: u64, files: &mut BTreeMap<String, Vec<u8>>, js: &str) -> u64 {
    let docs: BTreeSet<String> = files.keys().cloned().collect();
    files.insert("regions/a.js".into(), js.as_bytes().to_vec());
    files.insert("regions/b.js".into(), b"regions/a.js".to_vec());
    files.insert(format!("asset-{i}"), vec![0, 255, (i%256) as u8]);
    files.insert("sdui/math.mjs".into(), b"stale".to_vec());
    files.insert("sdui-csp.json".into(), b"stale".to_vec());
    files.insert("sdui/other.mjs".into(), js.as_bytes().to_vec());
    let mut expected = files.clone();
    let mut actual = files.clone();
    reference::attach(&docs, &mut expected).unwrap();
    adapted::publish::attach(&docs, &mut actual).unwrap();
    if actual != expected {
        let key = actual.keys().chain(expected.keys()).find(|k| actual.get(*k)!=expected.get(*k)).unwrap();
        let first = actual.get(key).zip(expected.get(key))
            .and_then(|(a,b)| a.iter().zip(b).position(|(x,y)| x!=y));
        panic!("publication batch ending at {i}, first difference in {key:?} at {first:?}, input {:?}, region {js:?}", files.get(key));
    }
    files.clear();
    docs.len() as u64
}

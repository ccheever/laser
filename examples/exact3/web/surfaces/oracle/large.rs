// A real publication, including an asset whose bytes cross the old 4*cap limit.
fn large_publication() {
    const GIB: usize = 1 << 30;
    // Exercise the last doubling without allocating another 4 GiB.
    let limit = u32::MAX as usize;
    assert_eq!(adapted::publish::grow(limit / 2), limit - 1);
    assert_eq!(adapted::publish::grow(limit / 2 + 1), limit);
    assert_eq!(adapted::publish::grow(limit), limit);
    let mut blob = vec![0; GIB];
    for i in [0, GIB / 2, GIB - 1] {
        blob[i] = 0xff;
    }
    let docs = BTreeSet::from(["index.html".to_string()]);
    let mut files = BTreeMap::from([
        ("blob.bin".to_string(), blob),
        ("index.html".to_string(), b"<head></head><p style='a:b'>".to_vec()),
    ]);
    let mut expected = files.clone();
    reference::attach(&docs, &mut expected).unwrap();
    adapted::publish::attach(&docs, &mut files).unwrap();
    assert!(files == expected, "large publication differs from Rust");
    println!("{}", files["blob.bin"].len());
}

fn retry_publication() {
    // This document alone exceeds the initial 1 MiB scratch ceiling.
    let docs = BTreeSet::from(["index.html".to_string()]);
    let mut html = b"<head></head><p style='a:b'>".to_vec();
    html.resize((1 << 20) + 1, b'x');
    let mut files = BTreeMap::from([("index.html".to_string(), html)]);
    let mut expected = files.clone();
    reference::attach(&docs, &mut expected).unwrap();
    adapted::publish::attach(&docs, &mut files).unwrap();
    assert!(files == expected, "publication retry differs from Rust");
}

// Cross both span-batch boundaries, including a mixed header/tag batch.
fn probe_windows() {
    for length in [254, 255, 256, 257, 258, 259, 260, 261, 262, 263, 264, 4096] {
        for suffix in ["", "é", "🦀"] {
            let origin = format!("https://{}{suffix}", "x".repeat(length));
            let cfg = sdui::stream::StreamingHeadConfig {
                import_map: BTreeMap::new(), stream_script_src: "".into(),
                inline_css: None, frame_origins: vec![origin.clone()],
            };
            assert_eq!(sdui::stream::emit_streaming_document_head(&cfg),
                       adapted::stream::emit_streaming_document_head(&cfg));
            let pairs = vec![(origin.as_str(), "z"); 1025];
            let mut nodes = vec![origin.as_str(); 2050];
            let reference = |nodes: &[&str]| {
                let facts = plan::Plan {
                    fetches: (0..pairs.len()).map(|headers| plan::Fetch { headers }).collect(),
                    pairs: &pairs, nodes,
                };
                assert_eq!(plan_uses_sdui(&facts), adapted::publish::plan_uses_sdui(&facts));
            };
            reference(&nodes);
            nodes[2049] = "remote-surface";
            reference(&nodes);
            nodes[0] = "widget-surface";
            reference(&nodes);
        }
    }
}

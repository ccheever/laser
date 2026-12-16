fn main() {
    if std::env::args().nth(1).as_deref() == Some("large") {
        retry_publication();
        return large_publication();
    }
    let src = " //hello\n a b";
    let id = "s1";
    let body = "<p>safe</p>";
    let js = "if(node.getAttribute(name)!==String(value))node.setAttribute(name,value);";
    let cfg = sdui::stream::StreamingHeadConfig {
        import_map: BTreeMap::new(),
        stream_script_src: "/stream.mjs".into(),
        inline_css: None,
        frame_origins: vec![],
    };
    let plan = plan::Plan {
        fetches: vec![],
        pairs: &[],
        nodes: &["remote-surface"],
    };
    let mut attributes = vec![];
    push_surface_attr(&plan, 0, &mut attributes);
    let mut docs = BTreeSet::new();
    docs.insert("index.html".into());
    let mut expected = BTreeMap::new();
    expected.insert("index.html".into(), b"<head></head><p style='z'>".to_vec());
    let files = expected.clone();
    reference::attach(&docs, &mut expected).unwrap();
    let mut passed = 0;
    let mut refused = 0;
    for skipped in [false, true] {
        let mut a = vec![];
        let mut f = files.clone();
        let results = if skipped {
            skipped::publish::push_surface_attr(&plan, 0, &mut a);
            skipped::publish::attach(&docs, &mut f).unwrap();
            [
                skipped::emit_module_js(src) == sdui::emit_module_js(src),
                skipped::stream::sha256_b64(body.as_bytes())
                    == sdui::stream::sha256_b64(body.as_bytes()),
                skipped::stream::emit_streaming_document_head(&cfg)
                    == sdui::stream::emit_streaming_document_head(&cfg),
                skipped::stream::emit_deferred_slot_template(id, body)
                    == sdui::stream::emit_deferred_slot_template(id, body),
                skipped::publish::rewrite_dynamic_styles_to_cssom(js)
                    == reference::rewrite_dynamic_styles_to_cssom(js),
                skipped::publish::plan_uses_sdui(&plan) == plan_uses_sdui(&plan),
                a == attributes,
                f == expected,
            ]
        } else {
            adapted::publish::push_surface_attr(&plan, 0, &mut a);
            adapted::publish::attach(&docs, &mut f).unwrap();
            [
                adapted::emit_module_js(src) == sdui::emit_module_js(src),
                adapted::stream::sha256_b64(body.as_bytes())
                    == sdui::stream::sha256_b64(body.as_bytes()),
                adapted::stream::emit_streaming_document_head(&cfg)
                    == sdui::stream::emit_streaming_document_head(&cfg),
                adapted::stream::emit_deferred_slot_template(id, body)
                    == sdui::stream::emit_deferred_slot_template(id, body),
                adapted::publish::rewrite_dynamic_styles_to_cssom(js)
                    == reference::rewrite_dynamic_styles_to_cssom(js),
                adapted::publish::plan_uses_sdui(&plan) == plan_uses_sdui(&plan),
                a == attributes,
                f == expected,
            ]
        };
        assert!(
            results.iter().all(|v| *v != skipped),
            "skipped={skipped} {results:?}"
        );
        if skipped {
            refused += results.len()
        } else {
            passed += results.len()
        }
    }
    println!("{passed} {refused}");
}

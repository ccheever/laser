// Check the public result of every adapter, including mutated output
// from a successful K call. The reference never links the fault shim.
fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    if mode == "large" {
        probe_windows();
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
    let docs = BTreeSet::from(["index.html".to_string()]);
    let mut files = BTreeMap::from([("index.html".to_string(), b"<head></head><p style='z'>".to_vec())]);
    let mut expected = files.clone();
    reference::attach(&docs, &mut expected).unwrap();
    let mut a = vec![];
    adapted::publish::push_surface_attr(&plan, 0, &mut a);
    adapted::publish::attach(&docs, &mut files).unwrap();
    let checks = [
        ("exact_stream_brotli_bytes", adapted::stream::exact_stream_brotli_bytes() == sdui::stream::exact_stream_brotli_bytes()),
        ("webview_bridge_brotli_bytes", adapted::webview::webview_bridge_brotli_bytes() == sdui::webview::webview_bridge_brotli_bytes()),
        ("brotli_size", adapted::brotli_size(src) == sdui::brotli_size(src)),
        ("emit_module_js", adapted::emit_module_js(src) == sdui::emit_module_js(src)),
        ("sha256_b64", adapted::stream::sha256_b64(body.as_bytes()) == sdui::stream::sha256_b64(body.as_bytes())),
        ("emit_streaming_document_head", adapted::stream::emit_streaming_document_head(&cfg) == sdui::stream::emit_streaming_document_head(&cfg)),
        ("head_windows", adapted::stream::head_windows(&cfg, 512) == sdui::stream::emit_streaming_document_head(&cfg)),
        ("emit_deferred_slot_template", adapted::stream::emit_deferred_slot_template(id, body) == sdui::stream::emit_deferred_slot_template(id, body)),
        ("rewrite_dynamic_styles_to_cssom", adapted::publish::rewrite_dynamic_styles_to_cssom(js) == reference::rewrite_dynamic_styles_to_cssom(js)),
        ("plan_uses_sdui", adapted::publish::plan_uses_sdui(&plan) == plan_uses_sdui(&plan)),
        ("push_surface_attr", a == attributes),
        ("attach", files == expected),
        ("asset", constants::asset(0) == sdui::HOST_CORE_MJS.as_bytes()),
        ("limit", constants::limit(0) == sdui::CHUNK1_MAX_BROTLI),
    ];
    for (name, equal) in checks {
        if equal != mode.is_empty() {
            eprintln!("unexpected result: {name}");
            std::process::exit(1);
        }
        println!("{name}");
    }
}
fn poison() -> bool {
    matches!(std::env::args().nth(1).as_deref(), Some("fault" | "skip"))
}

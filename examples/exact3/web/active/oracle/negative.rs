#[test]
fn web_active_negative_controls() {
    use base64::Engine;
    let reader = include_bytes!(concat!(env!("OUT_DIR"), "/reader.wasm"));
    let k_reader =
        std::fs::read(std::path::Path::new(env!("ACTIVE_DIR")).join("webactive.wasm")).unwrap();
    let original =
        std::fs::read(std::path::Path::new(env!("ACTIVE_DIR")).join("reference_out/reader.wasm"))
            .unwrap();
    assert_ne!(&original, &k_reader);
    assert_eq!(reader.as_slice(), k_reader.as_slice());
    assert_eq!(k::grow(1 << 31), u32::MAX as usize);
    let compiled = contract::compile("component App:\n  view:\n    text \"Static\"\n").unwrap();
    let plan = crate::plan::Plan::new(&compiled);
    let mut published = crate::plan::Plan::new(&compiled);
    published
        .facts
        .replies
        .select_reader(0, exact_plan::Code { offset: 0, len: 0 });
    let mut emitted = String::new();
    crate::live_replies::emit(&published, &mut Default::default(), &mut emitted);
    assert!(emitted.contains(&base64::engine::general_purpose::STANDARD.encode(reader)));
    let run = |fault| {
        let mut census = crate::census::Census::default();
        let mut page = crate::active::Active::default();
        k::trace(fault);
        let marked = page.node(
            &plan,
            exact_plan::NodesId(0),
            false,
            false,
            false,
            &mut census,
        );
        let script = page.script(&plan, Default::default(), &mut census);
        ((marked, script, census.refusals.len()), k::finish())
    };
    let (answer, trace) = run("");
    for fault in ["page.project", "web_active_event_shape"] {
        let (replacement, other) = run(fault);
        assert_eq!(replacement, answer);
        assert!(trace.lines().any(|l| l == format!("{fault} 1")));
        assert!(!other.lines().any(|l| l.starts_with(fault)));
        assert_ne!(trace, other);
    }

    let readers = |fault| {
        let r = crate::live_replies::Replies::default();
        k::trace(fault);
        let answer = (r.sites.contains(&1), r.enabled());
        (answer, k::finish())
    };
    let (answer, trace) = readers("");
    for fault in ["reply.contains", "web_active_replies_enabled"] {
        let (replacement, other) = readers(fault);
        assert_eq!(replacement, answer);
        assert!(trace.lines().any(|l| l == format!("{fault} 1")));
        assert!(!other.lines().any(|l| l.starts_with(fault)));
        assert_ne!(trace, other);
    }
}

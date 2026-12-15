fn frame_origin(
    plan: &Plan,
    site: usize,
    node: &NodesRow,
    declared: Option<&Vec<String>>,
    standalone: bool,
) -> Result<Option<String>, &'static str> {
    let kind = if props::binding(plan, site, PropId::Src).is_none() {
        0
    } else if value(plan, node, PropId::Src).is_none() {
        1
    } else {
        2
    };
    let sandbox = value(plan, node, PropId::Sandbox);
    let handlers: Vec<u8> = node
        .handlers
        .iter()
        .map(|id| match plan.handler(id).event {
            EventKind::Load => 0,
            EventKind::Message => 1,
            _ => 2,
        })
        .collect();
    let src = value(plan, node, PropId::Src).unwrap_or_default();
    let (origins, ends) = crate::kw::table(declared.into_iter().flatten().map(String::as_str));
    let mut dst = vec![0; src.len() * 8 + 32];
    let n = crate::kw::k::web_preview_admit(
        standalone.into(),
        props::binding(plan, site, PropId::Partition)
            .is_some()
            .into(),
        kind,
        sandbox.is_some().into(),
        sandbox.unwrap_or("").as_bytes(),
        &handlers,
        src.as_bytes(),
        &origins,
        &ends,
        &mut dst,
    )
    .unwrap();
    crate::kw::observed("admit");
    match n {
        -7=>Err("A preview needs a standalone document to set its frame navigation policy."),
        -8=>Err("A partitioned browser tab requires a native browser host. Use a sandboxed preview on web."),
        -9=>Err("A preview needs a src URL."),
        -10=>Err("A preview needs a literal sandbox policy. Use sandbox=\"\" for a passive document."),
        -11=>Err("Preview sandbox tokens may allow scripts, forms and an isolated origin."),
        -12=>Err("Preview readiness messages need allow-scripts and allow-same-origin on a separately hosted preview."),
        -13=>Err("A preview frame delivers load and message handlers."),
        -14=>Err("A preview src must be an absolute HTTPS or loopback HTTP URL without credentials."),
        -15=>Err("The preview src must use an origin declared in web_previews."),
        -16=>Err("Set web_previews.origin or web_previews.origins in app.json for bound URLs and allow-same-origin frames."),
        0=>Ok(None),
        _=>{
            dst.truncate(n.try_into().unwrap());
            Ok(Some(String::from_utf8(dst).unwrap()))
        }
    }
}

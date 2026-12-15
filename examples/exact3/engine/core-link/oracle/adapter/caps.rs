pub(crate) fn command(p: &Plan, bit: u32) -> bool {
    let q = strings(p);
    let mut mask = 0;
    p.each_code(&mut |row| {
        let code = p.read_code(p.code(row)).0;
        let flags = ffi::cl_scan_commands(&q.a, &q.text, code).unwrap();
        assert_ne!(flags, u32::MAX);
        mask |= flags;
    });
    mask & bit != 0
}
pub(crate) fn paints(p: &Plan) -> (u32, Vec<exact_plan::BindingsId>) {
    let (q, rows) = raw_layers(p);
    let mut ids = vec![0; p.bindings.len()];
    let mut scratch = vec![0; 4 * p.bindings.len()];
    let result = ffi::cl_decode_layers(&rows, &q.a, &q.text, &mut scratch, &mut ids).unwrap();
    let end = (result >> 32) as usize;
    (
        result as u32,
        ids[..end]
            .iter()
            .copied()
            .map(exact_plan::BindingsId)
            .collect(),
    )
}
pub(crate) fn clipboard(p: &Plan, value: &serde_json::Value) -> Result<bool, String> {
    let mut counts = Vec::new();
    let required = exact_core_plan::clipboard_writer_required(p);
    exact_core_plan::any_command(p, |name, argc| {
        if exact_core_plan::clipboard_command(p, name) {
            counts.push(u32::try_from(argc).unwrap_or(u32::MAX));
        }
        false
    });
    let bytes = serde_json::to_vec(value).unwrap();
    match ffi::cl_clipboard_writer(required, &counts, &bytes).unwrap() {
        0 => Ok(false),
        1 => Ok(true),
        2 => Err("copyText takes one text argument".into()),
        3 => Err("copyText(text) requires the clipboard.write grant in app.json".into()),
        _ => panic!("invalid serialized manifest"),
    }
}
pub(crate) fn clipboard_link(p: &Plan) -> &'static str {
    let module = p
        .modules
        .iter()
        .any(|row| exact_core_plan::clipboard_module(p, row));
    let named = p.strings.iter().any(|name| name == "copyText");
    let shadowed = p.module_named("copyText").is_some();
    let mut counts = Vec::new();
    exact_core_plan::any_command(p, |name, argc| {
        if name == "copyText" {
            counts.push(u32::try_from(argc).unwrap_or(u32::MAX))
        }
        false
    });
    match ffi::cl_clipboard_link(module, named, shadowed, &counts).unwrap() {
        0 => "None",
        1 => "Some(exact_core_plan::admit_clipboard::<false>)",
        2 => "Some(exact_core_plan::admit_clipboard::<true>)",
        _ => unreachable!(),
    }
}
pub(crate) fn presses(p: &Plan) -> Vec<exact_plan::BindingsId> {
    let (q, rows) = raw_layers(p);
    let mut ids = vec![0; p.bindings.len()];
    let n = ffi::cl_press(&rows, &q.a, &q.text, &mut ids).unwrap();
    ids[..n as usize]
        .iter()
        .copied()
        .map(exact_plan::BindingsId)
        .collect()
}
pub(crate) fn nodes(p: &Plan) -> u32 {
    let (q, rows) = raw_layers(p);
    let (tabs, nodes, _) = node_tables(p);
    let mut marks = vec![0; p.nodes.len()];
    let result = ffi::cl_nodes(&tabs, &nodes, &rows, &q.a, &q.text, &mut marks).unwrap();
    assert_ne!(result, u32::MAX);
    result
}
pub(crate) fn refresh(p: &Plan) -> Vec<exact_core_plan::AdmissionSite> {
    use exact_core_plan::AdmissionSite as S;
    let (q, rows) = raw_layers(p);
    let (_, nodes, events) = node_tables(p);
    let capacity: usize = p
        .nodes
        .iter()
        .map(|n| n.bindings.len as usize + n.handlers.len as usize)
        .sum();
    let mut sites = vec![0; 3 * capacity];
    let n = ffi::cl_refresh(&nodes, &rows, &q.text, &events, &mut sites).unwrap();
    sites[..3 * n as usize]
        .chunks_exact(3)
        .map(|s| {
            let owner = exact_plan::NodesId(s[1]);
            match s[0] {
                0 => S::Handler(owner, exact_plan::HandlersId(s[2])),
                1 => S::NodeBinding(owner, exact_plan::BindingsId(s[2])),
                _ => unreachable!(),
            }
        })
        .collect()
}

pub(crate) fn bodies(p: &Plan, session: bool, development: bool) -> Result<String, String> {
    let rows = body_rows(p);
    let mut order = vec![0; rows.len() / 2];
    let max = rows.chunks_exact(2).map(|r| r[1]).max().unwrap_or(0);
    let mut steps = vec![0; 2 * max as usize];
    let mut dst = vec![0; 1024];
    loop {
        let result = ffi::cl_body_links(
            &rows,
            &p.code,
            session,
            development,
            &mut order,
            &mut steps,
            &mut dst,
        )
        .unwrap();
        match result >> 32 {
            0 | 1 => {
                dst.truncate(result as u32 as usize);
                let s = String::from_utf8(dst).unwrap();
                return if result >> 32 == 0 { Ok(s) } else { Err(s) };
            }
            2 => dst.resize(dst.len().checked_mul(2).unwrap(), 0),
            _ => panic!("invalid body projection"),
        }
    }
}

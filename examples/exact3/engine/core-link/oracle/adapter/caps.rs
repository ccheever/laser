// A single ABI loan can have u32::MAX elements. Do not request
// 2^32 when doubling a buffer that has just reached 2^31.
pub(crate) fn larger(n: usize) -> usize {
    let next = n.saturating_mul(2).min(u32::MAX as usize);
    assert!(next > n, "a single K loan exceeds u32::MAX");
    next
}

pub(crate) fn queries(p: &Plan) -> u32 {
    scan(p, ffi::cl_queries)
}
pub(crate) fn surface(p: &Plan) -> u32 {
    scan(p, ffi::cl_surface)
}
fn scan(
    p: &Plan,
    op: fn(&[u32], &[u8], &[u8], &mut [u32], &mut [u64]) -> Result<u32, ffi::LaserError>,
) -> u32 {
    let q = columns::Tables::new(p);
    let mut work = vec![0; q.p.len()];
    let mut output = vec![0; 2 * (q.p.len() + p.code.len()) + 8];
    loop {
        match op(&q.p, &q.text, &p.code, &mut work, &mut output).unwrap() {
            u32::MAX => panic!("bad plan projection"),
            n if n == u32::MAX - 1 => output.resize(crate::bridge::larger(output.len()), 0),
            n => return n,
        }
    }
}
pub(crate) fn command(p: &Plan, bit: u32) -> bool {
    queries(p) & bit != 0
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
    let flags = queries(p);
    let q = value_rows(value);
    match ffi::cl_value_grant(flags, &q.a, &q.text).unwrap() {
        0 => Ok(false),
        1 => Ok(true),
        2 => Err("copyText takes one text argument".into()),
        3 => Err("copyText(text) requires the clipboard.write grant in app.json".into()),
        _ => panic!("invalid serialized manifest"),
    }
}
pub(crate) fn clipboard_link(p: &Plan) -> &'static str {
    match (queries(p) >> 10) & 3 {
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
            2 => dst.resize(crate::bridge::larger(dst.len()), 0),
            _ => panic!("invalid body projection"),
        }
    }
}

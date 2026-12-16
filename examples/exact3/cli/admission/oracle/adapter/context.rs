// Projection of foreign, already-typed arguments. All row numbers and
// source IDs retain their provider order.
fn word(dst: &mut Vec<u8>, src: &[u8]) {
    dst.extend(u32::try_from(src.len()).unwrap().to_le_bytes());
    dst.extend(src);
}

fn location(r: &mut Reader<'_>, label: String) -> (String, Range) {
    (
        label.clone(),
        Range {
            file: label,
            start: r.num(),
            end: r.num(),
            line: r.num(),
            column: r.num(),
        },
    )
}

fn point(dst: &mut Vec<u32>, row: Option<(&Path, contract_syntax::Span)>) {
    dst.extend(row.map_or([u32::MAX, 0, 0, 0], |(_, s)| {
        [s.source_id, s.line, s.col, s.end_col]
    }));
}

fn ranges(
    ctx: &AdmissionContext<'_>,
    key: &str,
    listed: bool,
    missing: bool,
    set: Option<&BTreeSet<AdmissionSite>>,
) -> Vec<(String, Range)> {
    use exact_plan::ResourcesId;
    use std::os::unix::ffi::OsStrExt;
    let plan = ctx.plan;
    let map = ctx.map;
    let tables = cli_projection::Tables::new(plan);
    let mut ids = Vec::new();
    for entry in set.into_iter().flatten() {
        ids.extend(match *entry {
            AdmissionSite::Node(n) => [0, n.0, 0],
            AdmissionSite::Handler(n, h) => [1, n.0, h.0],
            AdmissionSite::ModuleSource(s) => [2, s.0, 0],
            AdmissionSite::Send(s) => [3, s.0, 0],
            AdmissionSite::Binding(b) => [4, b.0, 0],
            AdmissionSite::NodeBinding(n, b) => [5, n.0, b.0],
            AdmissionSite::Resource(r) => [6, r.0, 0],
        });
    }
    let mut extra = Vec::new();
    let mut names = Vec::new();
    for n in plan.nodes.iter() {
        let parent = n.arm.and_then(|a| plan.region(plan.arm(a).region).parent);
        extra.extend([
            n.node_type as u32,
            n.parent.map_or(u32::MAX, |p| p.0),
            parent.map_or(u32::MAX, |p| p.0),
        ]);
    }
    for h in plan.handlers.iter() {
        let name = format!("{:?}", h.event);
        extra.extend([names.len() as u32, name.len() as u32]);
        names.extend(name.as_bytes());
    }
    let mut work = vec![0; plan.actions.len()];
    let mut native = vec![0; work.len() + 1];
    let mut requests = vec![0; 16];
    loop {
        let n = k::xcli_admit_requests(
            key.as_bytes(),
            ctx.host.as_bytes(),
            listed,
            missing,
            &ids,
            &tables.p,
            &tables.text,
            &plan.code,
            &extra,
            &names,
            &mut work,
            &mut native,
            &mut requests,
        )
        .unwrap() as usize;
        assert_ne!(n, 0);
        if n > requests.len() {
            requests.resize(n, 0);
            continue;
        }
        requests.truncate(n);
        break;
    }
    let mut points = Vec::new();
    let mut result = Vec::new();
    for req in requests[1..].chunks_exact(3) {
        let i = req[1] as usize;
        let id = req[2] as u32;
        let mut pair = |first, second| {
            point(&mut points, first);
            point(&mut points, second)
        };
        let node = || map.node(i).map(|(file, (s, _))| (file, s));
        match req[0] {
            1 => {
                for row in map.tool_names() {
                    pair(Some(row), None)
                }
            }
            2 => {
                for row in map.translation_calls() {
                    pair(Some(row), None)
                }
            }
            3 => {
                for table in plan.locales.iter() {
                    let root = map.compiled_app_root().as_os_str().as_bytes();
                    let name = plan.str(table.name).as_bytes();
                    let mut d = vec![0; root.len() + name.len() + 40];
                    let n = k::xcli_admit_locale(root, name, &mut d).unwrap();
                    let mut r = Reader(&d[..usize::try_from(n).unwrap()]);
                    let bytes = r.num();
                    let label = rel_display(ctx.cwd, &String::from_utf8_lossy(&r.0[..bytes]));
                    r.0 = &r.0[bytes..];
                    result.push(location(&mut r, label));
                }
            }
            4 => pair(node(), None),
            5 => pair(map.binding_source(i, BindingKind::Style, id as u16), node()),
            6 => pair(map.binding_source(i, BindingKind::Prop, id as u16), node()),
            7 => pair(
                map.handler_source(i, plan.handler(exact_plan::HandlersId(id)).event),
                node(),
            ),
            8 => pair(map.resource_source(ResourcesId(i as u32)), None),
            9 => pair(map.command(ActionsId(i as u32), id as usize), None),
            _ => unreachable!(),
        }
    }
    let (mut paths, mut text, mut files) = (Vec::new(), Vec::new(), Vec::new());
    let sources = map.compiled_sources().collect::<Vec<_>>();
    for (file, src) in &sources {
        let path = file.as_os_str().as_bytes();
        files.extend([
            paths.len() as u32,
            path.len() as u32,
            text.len() as u32,
            src.len() as u32,
        ]);
        paths.extend(path);
        text.extend(src.as_bytes());
    }
    let mut order = vec![0; points.len() / 4];
    let mut d = vec![0; points.len() / 8 * 20];
    let n = k::xcli_admit_ranges(
        requests[0] as u32,
        &paths,
        &text,
        &files,
        &points,
        &mut order,
        &mut d,
    )
    .unwrap();
    let mut r = Reader(&d[..usize::try_from(n).unwrap()]);
    while !r.0.is_empty() {
        let label = rel_display(ctx.cwd, &sources[r.num()].0.to_string_lossy());
        result.push(location(&mut r, label));
    }
    result
}

pub(super) fn refusal_ranges(
    ctx: &AdmissionContext<'_>,
    key: Option<&str>,
    sites: &BTreeSet<AdmissionSite>,
) -> Vec<(String, Range)> {
    ranges(ctx, key.unwrap_or_default(), true, false, Some(sites))
}

pub(super) fn push_admission_missing(
    ctx: &AdmissionContext<'_>,
    missing: &BTreeMap<String, usize>,
    admission_sites: &Sites,
    guidance_for: impl Fn(&str) -> Option<String>,
    findings: &mut Vec<Diagnostic>,
    text_lines: &mut Vec<String>,
    error_count: &mut usize,
) {
    let mut keys = Vec::new();
    for (key, count) in missing {
        word(&mut keys, key.as_bytes());
        keys.extend((*count as u64).to_le_bytes());
    }
    let mut sites = Vec::new();
    for key in admission_sites.keys() {
        word(&mut sites, key.as_bytes())
    }
    let mut reply = [0; 4];
    let mut cursor = 0;
    while k::xcli_admit_next(&keys, &sites, cursor, *error_count as u64, &mut reply).unwrap() {
        let key = Reader(&keys[cursor as usize..]).text();
        cursor = reply[0] as u32;
        *error_count = reply[3] as usize;
        let entry = reply[2]
            .checked_sub(1)
            .map(|i| admission_sites.values().nth(i as usize).unwrap());
        let ranges = ranges(ctx, &key, entry.is_some(), true, entry);
        let (hint, msg) = advice(
            ctx.host,
            &key,
            reply[1] as usize,
            !ranges.is_empty(),
            entry.is_some(),
            &guidance_for,
        );
        findings.push(host_finding(ctx, msg, Some(key), hint, ranges, text_lines));
    }
}

use crate::agent_transport::{plan, unpack as decode_tree};
use exact_plan::Plan;

// Only the declared tuple layout is converted here. No names are
// interpreted and no absent member is defaulted by the adapter.
fn array(v: Value) -> Vec<Value> {
    let Value::Array(values) = v else {
        unreachable!()
    };
    values
}
fn tuple<const N: usize>(v: Value) -> [Value; N] {
    array(v).try_into().unwrap()
}
fn string(v: Value) -> String {
    let Value::String(s) = v else { unreachable!() };
    s
}
fn optional_string(v: Value) -> Option<String> {
    match v {
        Value::Null => None,
        s => Some(string(s)),
    }
}
fn strings(v: Value) -> Vec<String> {
    array(v).into_iter().map(string).collect()
}
fn bit(v: Value) -> bool {
    v.as_bool().unwrap()
}
fn unpack_route(v: Value) -> RouteEntry {
    let [
        name,
        pattern,
        url_template,
        path_params,
        parent,
        tab,
        render,
        activate,
    ] = tuple(v);
    RouteEntry {
        name: string(name),
        pattern: string(pattern),
        url_template: string(url_template),
        path_params: strings(path_params),
        parent: optional_string(parent),
        tab: bit(tab),
        render: string(render),
        activate: string(activate),
    }
}
fn unpack_shape(v: Value) -> ShapeEntry {
    let [name, schema] = tuple(v);
    ShapeEntry {
        name: string(name),
        schema,
    }
}
fn unpack_tool(v: Value) -> ToolEntry {
    let [
        name,
        title,
        description,
        consequence,
        additive,
        idempotent,
        closed,
        available,
        fails,
        input_schema,
        entities,
        output_schema,
        hints,
        doors,
        digest,
    ] = tuple(v);
    let [read, effect, untrusted] = tuple(hints);
    let Value::Object(map) = entities else {
        unreachable!()
    };
    ToolEntry {
        name: string(name),
        title: string(title),
        description: string(description),
        consequence: string(consequence),
        additive: bit(additive),
        idempotent: bit(idempotent),
        closed: bit(closed),
        has_available_guard: bit(available),
        has_fails_guard: bit(fails),
        input_schema,
        output_schema,
        parameter_entities: map
            .into_iter()
            .map(|(key, value)| (key, string(value)))
            .collect(),
        annotations: ToolAnnotations {
            read_only_hint: bit(read),
            consequential_hint: bit(effect),
            untrusted_content_hint: bit(untrusted),
        },
        doors: strings(doors),
        face_digest: optional_string(digest),
    }
}
fn unpack_manifest(v: Value) -> AgentManifest {
    let [version, app, digest, routes, queries, shapes, tools] = tuple(v);
    AgentManifest {
        schema_version: version.as_u64().unwrap().try_into().unwrap(),
        app_id: string(app),
        manifest_digest: string(digest),
        routes: array(routes).into_iter().map(unpack_route).collect(),
        query_params: strings(queries),
        shapes: array(shapes).into_iter().map(unpack_shape).collect(),
        tools: array(tools).into_iter().map(unpack_tool).collect(),
    }
}

pub(crate) fn tables(p: &Plan) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    let routes = p
        .routes
        .iter()
        .flat_map(|r| {
            [
                r.name.0,
                r.pattern.0,
                r.parent.map_or(u32::MAX, |q| q.0),
                r.tab as u32,
                r.notfound as u32,
                r.render as u32,
                r.activate as u32,
            ]
        })
        .collect();
    let queries = p.query_params.iter().map(|q| q.name.0).collect();
    let maxima = p.list_maxima.iter().map(|l| l.maximum).collect();
    (routes, queries, maxima)
}

/// Build the capability manifest for a validated plan.
pub fn agent_manifest(p: &Plan) -> Result<AgentManifest, String> {
    let (plan, text) = plan(p);
    let (routes, queries, maxima) = tables(p);
    let mut used = [0; 5];
    let mut cap = 1024;
    let mut rows = Vec::new();
    let mut buf = Vec::new();
    let mut frames = vec![0; 4 * p.types.len() + 4];
    let mut tmp = Vec::new();
    let mut work = vec![0; 3 * p.types.len().max(queries.len())];
    let tools = loop {
        rows.resize(cap, 0);
        buf.resize(cap, 0);
        tmp.resize(cap, 0);
        let n = cli_k::cli_manifest_start(
            &plan,
            &text,
            p.app_id.as_bytes(),
            &routes,
            &queries,
            &maxima,
            &mut work,
            &mut frames,
            &mut tmp,
            &mut used,
            &mut rows,
            &mut buf,
        )
        .unwrap();
        if n == -1 {
            cap *= 2;
            continue;
        }
        break u32::try_from(n).unwrap();
    };
    let mut scan = crate::agent_transport::scan_columns(p);
    let mut loan = 512;
    let mut meta = [0; 2];
    let mut face = Vec::new();
    let mut data = Vec::new();
    let mut sig = Vec::new();
    let mut fields = Vec::new();
    let mut order = Vec::new();
    let mut aux = Vec::new();
    let mut err = Vec::new();
    let mut digest = [0; 64];
    while used[4] < tools {
        let hash_len = loop {
            face.resize(loan, 0);
            data.resize(loan, 0);
            sig.resize(loan, 0);
            fields.resize(loan, 0);
            order.resize(loan, 0);
            aux.resize(loan, 0);
            frames.resize(loan.max(frames.len()), 0);
            tmp.resize(loan.max(tmp.len()), 0);
            err.resize(loan, 0);
            let n = cli_k::cli_prepare_face(
                &plan,
                &text,
                &used,
                &mut face,
                &mut data,
                &mut meta,
                &mut sig,
                &mut fields,
                &mut frames,
                &mut order,
                &mut aux,
                &mut tmp,
                &mut digest,
                &mut err,
            )
            .unwrap();
            if n == -1 {
                loan *= 2;
                continue;
            }
            if n <= -10 {
                return Err(std::str::from_utf8(&err[..(-10 - n) as usize])
                    .unwrap()
                    .into());
            }
            break usize::try_from(n).unwrap();
        };
        let checkpoint = used;
        loop {
            let size = cli_k::cli_append_tool(
                &plan,
                &text,
                &maxima,
                &face[..meta[0] as usize],
                &data[..meta[1] as usize],
                &digest[..hash_len],
                &mut scan,
                &mut frames,
                &mut used,
                &mut rows,
                &mut buf,
            )
            .unwrap();
            if size != -1 {
                assert!(size >= 0);
                break;
            }
            used = checkpoint;
            cap *= 2;
            rows.resize(cap, 0);
            buf.resize(cap, 0);
        }
    }
    let n = cli_k::cli_manifest_finish(&plan, &used, &mut rows).unwrap();
    let mut result = unpack_manifest(decode_tree(
        &rows[..usize::try_from(n).unwrap()],
        &buf[..used[1] as usize],
    ));
    result.manifest_digest = compute_manifest_digest(&result);
    Ok(result)
}

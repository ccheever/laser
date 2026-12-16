use crate::agent_transport::{Table, pack, unpack};

fn texts(v: &[String]) -> Value {
    Value::Array(v.iter().cloned().map(Value::String).collect())
}
fn optional(v: &Option<String>) -> Value {
    v.clone().map_or(Value::Null, Value::String)
}
fn route(v: &RouteEntry) -> Value {
    Value::Array(vec![
        v.name.clone().into(),
        v.pattern.clone().into(),
        v.url_template.clone().into(),
        texts(&v.path_params),
        optional(&v.parent),
        v.tab.into(),
        v.render.clone().into(),
        v.activate.clone().into(),
    ])
}
fn shape(v: &ShapeEntry) -> Value {
    Value::Array(vec![v.name.clone().into(), v.schema.clone()])
}
fn annotations(v: &ToolAnnotations) -> Value {
    Value::Array(vec![
        v.read_only_hint.into(),
        v.consequential_hint.into(),
        v.untrusted_content_hint.into(),
    ])
}
fn tool(v: &ToolEntry) -> Value {
    Value::Array(vec![
        v.name.clone().into(),
        v.title.clone().into(),
        v.description.clone().into(),
        v.consequence.clone().into(),
        v.additive.into(),
        v.idempotent.into(),
        v.closed.into(),
        v.has_available_guard.into(),
        v.has_fails_guard.into(),
        v.input_schema.clone(),
        Value::Object(
            v.parameter_entities
                .iter()
                .map(|(k, s)| (k.clone(), Value::String(s.clone())))
                .collect(),
        ),
        v.output_schema.clone(),
        annotations(&v.annotations),
        texts(&v.doors),
        optional(&v.face_digest),
    ])
}
pub(crate) fn manifest(v: &AgentManifest) -> Value {
    Value::Array(vec![
        v.schema_version.into(),
        v.app_id.clone().into(),
        v.manifest_digest.clone().into(),
        Value::Array(v.routes.iter().map(route).collect()),
        texts(&v.query_params),
        Value::Array(v.shapes.iter().map(shape).collect()),
        Value::Array(v.tools.iter().map(tool).collect()),
    ])
}

fn convert(mode: u32, input: &Value) -> Table {
    convert_table(mode, pack(input))
}

fn convert_table(mode: u32, (src, data): Table) -> Table {
    let mut cap = src.len().max(data.len()).max(256);
    let mut used = [0; 3];
    loop {
        let mut rows = vec![0; cap];
        let mut buf = vec![0; cap];
        let len = match mode {
            0..=2 => cli_k::cli_project(
                mode,
                &src,
                &data,
                &mut used,
                &mut rows,
                &mut buf,
                &mut vec![0; cap],
            )
            .unwrap(),
            3 | 4 => {
                cli_k::cli_mcp_progressive(mode == 4, &src, &data, &mut used, &mut rows, &mut buf)
                    .unwrap()
            }
            _ => cli_k::cli_to_json(mode - 4, &src, &data, &mut used, &mut rows, &mut buf).unwrap(),
        };
        if len == -1 {
            cap = crate::agent_transport::grow(cap);
            continue;
        }
        rows.truncate(usize::try_from(len).unwrap());
        buf.truncate(used[1] as usize);
        return (rows, buf);
    }
}
pub(crate) fn json_result(mode: u32, input: Value) -> Value {
    if (5..=9).contains(&mode) {
        // The five record writers route opaque strings by ordinal. Never
        // page the readers, selectors or hashes, which inspect their bytes.
        return crate::agent_transport::record_pages(&input, 8 << 20, |page| {
            convert_table(mode, page)
        });
    }
    let (rows, data) = convert(mode, &input);
    unpack(&rows, &data)
}
fn array_result(mode: u32, input: Value) -> Vec<Value> {
    let Value::Array(v) = json_result(mode, input) else {
        unreachable!()
    };
    v
}
pub(crate) fn compute_manifest_digest(m: &AgentManifest) -> String {
    let (rows, buf) = convert(10, &manifest(m));
    let n = rows.len() / 6;
    let mut stack = vec![0; n * 4];
    let mut order = vec![0; n];
    let mut tmp = vec![0; n];
    let cap = crate::agent_transport::digest_capacity(buf.len(), n.saturating_mul(12), 32);
    let mut bytes = vec![0; cap];
    let mut dst = [0; 64];
    loop {
        let len = cli_k::cli_manifest_hash(
            &rows, &buf, &mut stack, &mut order, &mut tmp, &mut bytes, &mut dst,
        )
        .unwrap();
        if len == -1 {
            bytes.resize(crate::agent_transport::grow(bytes.len()), 0);
            continue;
        }
        return std::str::from_utf8(&dst[..usize::try_from(len).unwrap()])
            .unwrap()
            .into();
    }
}
/// Progressive MCP tool table.
pub fn mcp_progressive_tools() -> Vec<Value> {
    array_result(3, Value::Null)
}
/// Progressive MCP tools, resources and summary.
pub fn project_mcp_progressive(m: &AgentManifest) -> Value {
    json_result(4, manifest(m))
}
/// Public browser tools.
pub fn project_webmcp(m: &AgentManifest) -> Vec<Value> {
    array_result(0, manifest(m))
}
/// App intent tools.
pub fn project_apple_intents(m: &AgentManifest) -> Vec<Value> {
    array_result(1, manifest(m))
}
/// App function tools.
pub fn project_android_appfunctions(m: &AgentManifest) -> Vec<Value> {
    array_result(2, manifest(m))
}
/// Web-visible manifest and reachable record shapes.
pub fn public_web_manifest(m: &AgentManifest) -> AgentManifest {
    let (src, data) = pack(&manifest(m));
    let n = src.len() / 6;
    // The subset fits in the original loans, including a blank digest.
    let mut rows = vec![0; src.len()];
    let mut buf = vec![0; data.len()];
    let mut used = [0; 3];
    let size = cli_k::cli_web_manifest(
        &src,
        &data,
        &mut vec![0; n],
        &mut vec![0; n],
        &mut vec![0; n],
        &mut used,
        &mut rows,
        &mut buf,
    )
    .unwrap();
    seal_manifest(unpack(
        &rows[..usize::try_from(size).unwrap()],
        &buf[..used[1] as usize],
    ))
}

fn seal_manifest(tree: Value) -> AgentManifest {
    let mut result = unpack_manifest(tree);
    result.manifest_digest = compute_manifest_digest(&result);
    result
}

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

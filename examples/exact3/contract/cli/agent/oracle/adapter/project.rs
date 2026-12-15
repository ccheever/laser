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
    let (src, data) = pack(input);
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
            cap *= 2;
            continue;
        }
        rows.truncate(usize::try_from(len).unwrap());
        buf.truncate(used[1] as usize);
        return (rows, buf);
    }
}
pub(crate) fn json_result(mode: u32, input: Value) -> Value {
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
    let mut bytes = vec![0; buf.len() + n * 12 + 32];
    let mut dst = [0; 64];
    loop {
        let len = cli_k::cli_manifest_hash(
            &rows, &buf, &mut stack, &mut order, &mut tmp, &mut bytes, &mut dst,
        )
        .unwrap();
        if len == -1 {
            bytes.resize(bytes.len() * 2, 0);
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
    let mut ids = vec![0; n];
    let mut counts = [0; 2];
    let size = cli_k::cli_public_web(
        &src,
        &data,
        &mut vec![0; n],
        &mut vec![0; n],
        &mut ids,
        &mut counts,
    )
    .unwrap();
    ids.truncate(usize::try_from(size).unwrap());
    let (tools, shapes) = ids.split_at(counts[0] as usize);
    let mut selected = AgentManifest {
        schema_version: m.schema_version,
        app_id: m.app_id.clone(),
        manifest_digest: String::new(),
        routes: m.routes.clone(),
        query_params: m.query_params.clone(),
        shapes: shapes
            .iter()
            .map(|&i| m.shapes[i as usize].clone())
            .collect(),
        tools: tools.iter().map(|&i| m.tools[i as usize].clone()).collect(),
    };
    selected.manifest_digest = compute_manifest_digest(&selected);
    selected
}

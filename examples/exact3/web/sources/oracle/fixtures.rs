// Compiled as a child test module of the original source owner.
// Only the wire format for borrowed inputs is shared with the ABI adapter.
use super::*;
use serde_json::{json, Value};

#[test]
fn capture_source_vectors() {
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../apps/web-fixture");
    let mut vectors = Vec::new();
    let mut capture = |name: &str, args: Value, result: Checked<String>| {
        vectors.push(json!([name, args, result]));
    };
    let requests = std::fs::read_to_string(base.join("requests/app.contract")).unwrap();
    let plain = std::fs::read_to_string(base.join("requests/resource.contract")).unwrap();
    let graph = plain.replace("  method \"POST\"\n", "").replace(
        "  body json",
        "  graphql \"query($payload: Payload!) { answer(payload: $payload) { title } }\"",
    );
    for input in [
        requests.clone(),
        plain,
        graph,
        requests.replace("X-Schema\" \"one", "X-Schema\" \"{alpha} {zeta}"),
        requests.replace("X-Schema\" \"one", "X-Schema\" \"Bearer {secret:token}"),
        std::fs::read_to_string(base.join("src3-items/app.contract")).unwrap(),
        std::fs::read_to_string(base.join("sources/app.contract")).unwrap(),
        std::fs::read_to_string(base.join("clock/app.contract")).unwrap(),
    ] {
        let compiled = contract::compile(&input).unwrap();
        let p = &Plan::new(&compiled);
        let t = Types::new(p);
        let pointer = p.fetches.iter().any(|f| !p.str(f.pointer).is_empty());
        capture(
            "helpers",
            json!([pointer as u8, request_helpers(p) as u8]),
            Ok(helpers(p)),
        );
        for r in &p.resources {
            let path = p.str(r.name);
            let structured = transactional(p) || p.facts.development || crate::routes::enabled(p);
            capture(
                "decode",
                json!([
                    r.ty.0,
                    t.rows,
                    t.fields,
                    t.offsets,
                    t.names,
                    "answer",
                    path,
                    1,
                    extended(p) as u8,
                    structured as u8,
                    0
                ]),
                decode(p, r.ty, "answer", Some(path)),
            );
        }
        for f in &p.fetches {
            let mut ty = Types::new(p);
            let start = p.sources[f.source.0 as usize].params.start as usize;
            for (i, (name, _)) in p.fetch_parts(f.params).enumerate() {
                ty.fields.push(p.source_params[start + i].ty.0);
                ty.names.extend_from_slice(name.as_bytes());
                ty.offsets.push(ty.names.len().try_into().unwrap());
            }
            let (headers, cuts) = strings(p.fetch_parts(f.headers).flat_map(|(n, v)| [n, v]));
            capture(
                "request",
                json!([
                    p.str(f.method),
                    p.str(f.url),
                    p.str(f.origin),
                    p.str(f.body),
                    p.str(f.document),
                    headers,
                    cuts,
                    f.params.len,
                    ty.rows,
                    ty.fields,
                    ty.offsets,
                    ty.names
                ]),
                request(p, f),
            );
            capture(
                "selected",
                json!([p.str(f.pointer), "answer"]),
                Ok(selected(p, f.pointer, "answer")),
            );
        }
        let runtime = crate::mutation::plan_transaction(p);
        let mut seed = 0x8134792eu32;
        for _ in 0..4 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let reuse = seed & 256 != 0;
            let late = seed & 128 != 0;
            let mutations = p
                .mutations
                .iter()
                .map(|m| {
                    (!m.refreshes.is_empty()) as u8
                        | (((m.mode == exact_plan::MutationMode::Queue) as u8) << 1)
                        | ((m.then.is_some() as u8) << 2)
                })
                .collect::<Vec<_>>();
            let hooks = [
                "function turn(body){",
                "forced=new Set();",
                "/*clock.release*/release();scan(true);verdict='Accepted';",
                "forced.clear();scan(false);verdict=",
                "}schedule();return verdict;",
                "turn(apply({failure:['error',turn.error.message,'']}))",
            ];
            let mut raw = hooks
                .iter()
                .filter(|hook| runtime.contains(**hook))
                .copied()
                .collect::<Vec<_>>()
                .join("\n");
            if !raw.contains("release();scan(true);verdict=") {
                raw.push_str("release();scan(true);verdict='Accepted';");
            }
            if seed % 4 == 0 {
                raw = raw.replace(hooks[5], "");
            }
            capture(
                "spent",
                json!([
                    raw,
                    retry_turn(p) as u8,
                    reuse as u8,
                    crate::admission::clock::enabled(p) as u8,
                    read_only(p) as u8,
                    keyed(p) as u8,
                    (!p.fetches.is_empty()) as u8,
                    crate::viewport_list::enabled(p) as u8,
                    0,
                    0,
                    late as u8,
                    p.facts.binding_graph.get() as u8,
                    mutations
                ]),
                spent(p, raw, reuse, &Default::default(), late),
            );
        }
        let raw = "/*gates.transition*//*gates.request*/";
        capture(
            "scalar_gate_rows",
            json!([
                raw,
                platforms(p) as u8,
                p.facts.worlds.enabled() as u8,
                crate::app_data::esm::enabled(p) as u8,
                crate::routes::repeat_page_gates(p) as u8
            ]),
            scalar_gate_rows(p, raw),
        );
    }
    let mut lines = vectors.iter().map(Value::to_string).collect::<Vec<_>>();
    lines.sort();
    lines.dedup();
    std::fs::write(
        std::env::var("WEB_SOURCES_VECTORS").unwrap(),
        lines.join("\n") + "\n",
    )
    .unwrap();
}

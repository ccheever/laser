use serde_json::{json, Value as Json};
use std::io::Write;

fn record(event: Json) {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var_os("COMPONENT_LOG").unwrap())
        .unwrap();
    writeln!(
        file,
        "{}",
        json!([std::thread::current().name().unwrap(), event])
    )
    .unwrap();
}

fn observed(p: &Plan) -> Json {
    json!([
        p.component_defs.len(),
        p.component_uses.len(),
        p.encode().len()
    ])
}

fn compile(src: &str) -> Result<Plan, contract::CompileError> {
    let result = contract::compile(src);
    let observation = match &result {
        Ok(p) => observed(p),
        Err(e) => json!([e.pass, e.id, e.span.line, e.span.col, e.message]),
    };
    record(json!(["compile", src, observation]));
    result
}

fn mapped(path: &Path) -> Result<(Plan, contract::SourceMap), contract::CompileError> {
    let result = contract::compile_path_mapped(path);
    if let Ok((p, map)) = &result {
        record(json!([
            "costs",
            std::fs::read_to_string(path).unwrap(),
            observed(p),
            map.component_code_costs(p),
            p.regions.len()
        ]));
    }
    result
}

fn source_all(
    path: &Path,
    src: &str,
    mapped: bool,
) -> Result<(Plan, Option<contract::SourceMap>), Vec<contract::CompileError>> {
    let result = contract::compile_path_source_all(path, src, mapped);
    let errors = result
        .as_ref()
        .err()
        .unwrap()
        .iter()
        .map(|e| json!([e.pass, e.id, e.span.line, e.span.col, e.message]))
        .collect::<Vec<_>>();
    record(json!(["all", src, errors]));
    result
}

fn pair_source(src: &str) -> Result<(Outcome, Outcome), String> {
    let result = compile_both_source(src);
    pair(src, &result);
    result
}

fn pair_path(path: &Path) -> Result<(Outcome, Outcome), String> {
    let result = compile_both_path(path);
    pair(&std::fs::read_to_string(path).unwrap(), &result);
    result
}

fn pair(src: &str, result: &Result<(Outcome, Outcome), String>) {
    let describe = |o: &Outcome| match o {
        Outcome::Accepted(p) => observed(p),
        Outcome::Refused(id) => json!(id),
    };
    match result {
        Ok((a, b)) => record(json!(["pair", src, describe(a), describe(b)])),
        Err(e) => record(json!(["front", src, e])),
    }
}

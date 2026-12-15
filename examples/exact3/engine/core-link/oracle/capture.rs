// This observer sits on contract's result boundary in a separate reference
// run. Core-link, the compiler and all test functions are unchanged.
use exact_plan::Plan;
pub use original::*;
use std::io::Write;

fn observe(p: &Plan) {
    use exact_core_link as link;
    let thread = std::thread::current();
    let suite = std::env::var("CL_SUITE").unwrap();
    let name = thread.name().unwrap();
    let kinds = p.nodes.iter().map(|n| n.node_type).collect::<Vec<_>>();
    let row = serde_json::json!([
        "images",
        format!("{suite}/{name}"),
        kinds,
        link::plan_uses_images(p),
        link::plan_uses_native_views(p),
        link::plan_uses_vectors(p)
    ]);
    let mut out = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var("CL_CAPTURE").unwrap())
        .unwrap();
    writeln!(out, "{row}").unwrap();
}

pub fn compile(s: &str) -> Result<Plan, CompileError> {
    original::compile(s).inspect(observe)
}
pub fn compile_inline(s: &str) -> Result<Plan, CompileError> {
    original::compile_inline(s).inspect(observe)
}
pub fn compile_at_tier(s: &str, t: ComponentTier) -> Result<Plan, CompileError> {
    original::compile_at_tier(s, t).inspect(observe)
}
pub fn compile_path(s: &std::path::Path) -> Result<Plan, CompileError> {
    original::compile_path(s).inspect(observe)
}

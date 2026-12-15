use super::*;
use std::io::Write;
#[test]
fn vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_CARRIER").unwrap()).unwrap();
    let mut b = exact_plan::builder::PlanBuilder::new(0, 0);
    let num = b.primitive(exact_plan::TypeKind::Number);
    let mut names = exact_plan::RUNNER_OWNED_SOURCES.to_vec();
    names.extend([
        "exactAccount",
        "exactSignIn",
        "exactSignOut",
        "ping",
        "exactFake",
        "process",
        "read",
        "send",
    ]);
    for &name in &names {
        let id = b.source(name, &[], num);
        if name == "send" {
            b.module(id, ("bridge", "local/m"), "send", true, false, "", "", "");
        }
        if name == "read" {
            b.fetch(
                id,
                "GET",
                "https://example.org/",
                "https://example.org",
                &[],
                &[],
                "",
                "",
                "",
            );
        }
    }
    let plan = b.finish().unwrap();
    let bytes =
        exact_js_ibex_compile::compile_module("m.js", "export function ping(){ return 42; }")
            .unwrap()
            .bytes;
    let c = IbexAppCarrier::from_plan(plan, bytes, EngineConfig::default()).unwrap();
    for (i, name) in names.into_iter().enumerate() {
        writeln!(f,"@export_abi\npub fn test_ibx_source_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn ibx_app_source(name: b{name:?}, module_row: {}, fetch: {})=={}",c.plan.module_named(name).is_some(),c.plan.fetch_named(name).is_some(),c.source_names().any(|n|n==name)).unwrap();
    }
}

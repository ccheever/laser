use super::*;
use std::io::Write;
#[test]
fn vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_RUNTIME").unwrap()).unwrap();
    let mut b = exact_plan::builder::PlanBuilder::new(0, 0);
    let num = b.primitive(exact_plan::TypeKind::Number);
    let names = [
        "ping",
        "process",
        "exact",
        "exactTime",
        "exactFake",
        "exac",
        "Exact",
        "startActivity",
    ];
    for name in names {
        b.source(name, &[], num);
    }
    let plan = b.finish().unwrap();
    let names_in = signatures_from_plan(&plan).unwrap();
    for (i, name) in names.iter().enumerate() {
        writeln!(f,"@export_abi\npub fn test_ibx_signature_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn ibx_signature(b{name:?})=={}",names_in.contains_key(*name)).unwrap();
    }
}

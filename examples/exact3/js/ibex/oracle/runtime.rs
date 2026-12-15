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
    let pair=[num,num];
    for name in names {
        b.source(name, if name == "ping" { &pair } else { &[] }, num);
    }
    let plan = b.finish().unwrap();
    let names_in = signatures_from_plan(&plan).unwrap();
    for (i, name) in names.iter().enumerate() {
        writeln!(f,"@export_abi\npub fn test_ibx_signature_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn ibx_signature(b{name:?})=={}",names_in.contains_key(*name)).unwrap();
    }

    writeln!(f,"@export_abi\npub fn test_ibx_plan_rows() -> bool:\n\tfacets no_gc, fuel\n\tvar c: FixedArray[u64, 2]=fixed_new()").unwrap();
    let mut done = 0;
    for (i, name) in names.iter().enumerate() {
        let sig = names_in.get(*name);
        let n = plan.sources[i].params.len;
        let mut expected = vec![1];
        if let Some(signature) = sig {
            expected.extend(vec![2; signature.args.len()]);
            expected.extend([3, 4]);
        }
        for tag in expected {
            writeln!(f,"\tif ibx_row(edit cursor: c.as_mut_slice(),rows: {},params: {n},done: {done},include_row: {},ok: true)!={tag} or c[0]!={i}: return false",names.len(),tag!=1 && sig.is_some()).unwrap();
            done = tag;
        }
    }
    writeln!(f,"\treturn ibx_row(edit cursor: c.as_mut_slice(), rows: {}, params: 0, done: {done}, include_row: true, ok: true)==5",names.len()).unwrap();
}

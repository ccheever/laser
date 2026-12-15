use super::{RuntimeFault, validate_plan_args_bytes};
use exact_js_ibex_compile::compile_module;
use exact_plan::builder::PlanBuilder;
use exact_plan::{Plan, TypeKind, TypesId, Value};
use std::{io::Write, num::NonZeroU32, rc::Rc};
fn lit(data: &[u8]) -> String {
    data.iter().map(|x| format!("\\x{x:02x}")).collect()
}
fn project(f: &mut std::fs::File, id: usize, p: &Plan, args: &[TypesId], inputs: &[Vec<u8>]) {
    let mut types = Vec::new();
    for (i, row) in p.types.iter().enumerate() {
        for v in [
            row.kind as u32,
            row.elem.map_or(u32::MAX, |v| v.0),
            row.fields.start,
            row.fields.len,
            p.list_maximum(TypesId(u32::try_from(i).unwrap())).map_or(0, |v| v.get()),
        ] {
            types.extend(v.to_le_bytes());
        }
    }
    let mut pool = Vec::new();
    let mut fields = Vec::new();
    for row in &p.fields {
        let s = p.str(row.name);
        for v in [row.ty.0, u32::try_from(pool.len()).unwrap(), u32::try_from(s.len()).unwrap()] {
            fields.extend(v.to_le_bytes());
        }
        pool.extend(s.as_bytes());
    }
    let params: Vec<_> = args.iter().flat_map(|id| id.0.to_le_bytes()).collect();
    writeln!(f,"fn ibx_schema_{id}(bytes: Slice[u8]) -> u32:\n\tfacets no_gc, fuel\n\treturn ibx_fixture(bytes:, params: b\"{}\", types: b\"{}\", fields: b\"{}\", pool: b\"{}\")",lit(&params),lit(&types),lit(&fields),lit(&pool)).unwrap();
    for (i, input) in inputs.iter().enumerate() {
        let want = match validate_plan_args_bytes(input, p, args) {
            Ok(()) => 0,
            Err(RuntimeFault::BadArguments { detail })
                if detail.starts_with("pass one plan list") =>
            {
                u32::MAX
            }
            Err(RuntimeFault::BadArguments { detail }) if detail.starts_with("argument ") => {
                detail.split_whitespace().nth(1).unwrap().parse().unwrap()
            }
            other => panic!("{other:?}"),
        };
        writeln!(f,"@export_abi\npub fn test_ibx_typed_{id}_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn ibx_schema_{id}(b\"{}\")=={want}",lit(input)).unwrap();
    }
}
#[test]
fn vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_TYPED").unwrap()).unwrap();
    let fx = build_fixture();
    let mut inputs = refusals();
    let good = valid_process_args().to_bytes();
    inputs.push(good.clone());
    for i in 0..good.len() {
        let mut v = good.clone();
        v[i] ^= 0x80;
        inputs.push(v);
    }
    project(&mut f, 0, &fx.plan, &fx.params, &inputs);
    for depth in [63, 64] {
        let mut b = PlanBuilder::new(0, 0);
        let mut ty = b.primitive(TypeKind::Unit);
        for _ in 0..depth {
            ty = b.option(ty);
        }
        let p = b.finish().unwrap();
        let mut v = vec![6, 1, 0, 0, 0];
        v.extend(vec![5; depth]);
        v.push(3);
        project(&mut f, depth, &p, &[ty], &[v]);
    }
}

extern crate windows_k;
use exact_plan::{asm::Asm, builder::PlanBuilder, Code, Opcode, Stdlib, TypeKind};
mod original {
    use exact_plan::bytecode::{instructions, page_derive, page_projection, PageProjection};
    use exact_plan::{Code, Opcode, Plan};
    include!(env!("PAGE_REFERENCE"));
}
#[path = "adapter/pages.rs"]
mod adapter;

fn main() {
    let mut tested = 0;
    let mut accepted = 0;
    let mut seed = 37u32;
    for enabled in [false, true] {
        let mut b = PlanBuilder::new(0, 0);
        let number = b.primitive(TypeKind::Number);
        let list = b.list(number);
        let record = b.record("Page", &[("items", list), ("other", number)]);
        let batch = b.list(record);
        let r = b.resource("paged", "batch", &[], batch, None);
        let other = b.resource("other", "items", &[], list, None);
        if enabled {
            b.resource_pages(r, number, Code::default(), Code::default(), 16);
        }
        let mut project = Asm::new();
        let end = project.label();
        project
            .load_resource(r)
            .each_item(Opcode::Map, end)
            .load_local(0)
            .field(0)
            .place(end)
            .call(Stdlib::Flat);
        let flat = b.code(project);
        let ok = b.derive("values", list, flat);
        let wrong = b.derive("wrong", number, flat);
        let mut plan = b.plan().clone();
        let rows = plan
            .derives
            .iter()
            .flat_map(|d| {
                [
                    d.body.offset,
                    d.body.len,
                    d.owner.map_or(u32::MAX, |a| a.0),
                    d.unsettled as u32,
                    d.ty.0,
                ]
            })
            .collect::<Vec<_>>();
        let mut cases = vec![plan.code(flat).to_vec()];
        for id in [r, other] {
            let mut a = Asm::new();
            a.load_resource(id);
            cases.push(a.finish());
        }
        for id in [ok, wrong] {
            let mut a = Asm::new();
            a.load_derive(id);
            cases.push(a.finish());
        }
        let offset = plan.code.len();
        for i in 0..500_000 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut body = cases[i % cases.len()].clone();
            let j = (seed >> 10) as usize % body.len();
            match i % 7 {
                1 => body.truncate(j),
                2 => body.push(40),
                3 => body[j] = seed as u8,
                4 => body.insert(j, (seed >> 8) as u8),
                5 => body[0] = (seed >> 18) as u8,
                _ => (),
            }
            let c = Code {
                offset: offset as u32,
                len: body.len() as u32,
            };
            plan.code.to_mut().truncate(offset);
            plan.code.to_mut().extend(&body);
            let expected = original::page_view(&plan, c).is_some();
            let found = adapter::paged(&plan, c, &rows);
            assert_eq!(found, expected, "{enabled} {body:?}");
            tested += 1;
            accepted += usize::from(found);
        }
    }
    println!("{tested} {accepted}");
}

use super::{
    error,
    graph::{blob, projection, rows},
    words,
};
use exact_plan::{
    asm::Asm, builder::PlanBuilder, bytecode::*, ArmsId, Code, DerivesId, Opcode, Plan,
    ResourcesId, SlotsId, Stdlib, TypeKind, Value,
};
use std::fs::write;

fn resources(dst: &mut Vec<u8>, p: &Plan) {
    projection(
        dst,
        p.resources
            .iter()
            .flat_map(|r| [r.ty.0, r.args.start, r.args.len, r.gate.start, r.gate.len]),
    );
}
fn view(dst: &mut Vec<u8>, v: Option<PageProjection>) {
    match v {
        Some(v) => words(dst, &[v.resource as _, v.field as _, v.item.0, v.pc as _]),
        None => words(dst, &[u32::MAX]),
    }
}
fn check_view(dst: &mut Vec<u8>, p: &Plan) {
    let b = p.derives[0].body;
    rows(dst, p);
    blob(dst, &p.code);
    resources(dst, p);
    projection(dst, p.resource_pages.iter().map(|v| v.resource.0));
    projection(
        dst,
        p.types.iter().flat_map(|t| {
            [
                t.kind as _,
                t.elem.map_or(u32::MAX, |x| x.0),
                t.fields.start,
                t.fields.len,
            ]
        }),
    );
    projection(dst, p.fields.iter().map(|f| f.ty.0));
    view(dst, page_projection(p, p.code(b)));
    view(dst, page_derive(p, 0));
}
fn key(dst: &mut Vec<u8>, p: &Plan, next: Code) {
    rows(dst, p);
    blob(dst, &p.code);
    resources(dst, p);
    projection(
        dst,
        p.slots.iter().map(|s| s.owner.map_or(u32::MAX, |v| v.0)),
    );
    projection(dst, p.args.iter().flat_map(|a| [a.expr.offset, a.expr.len]));
    words(dst, &[next.offset, next.len]);
    match page_query_key(p, ResourcesId(0), next) {
        Ok(a) => {
            dst.push(0);
            blob(dst, &a.finish());
        }
        Err(field) => dst.push(match field {
            "args" => 1,
            "gate" => 2,
            "next_expr" => 3,
            _ => unreachable!(),
        }),
    }
}
fn replace(p: &mut Plan, b: &[u8]) -> Code {
    let offset = p.code.len().try_into().unwrap();
    p.code.to_mut().extend(b);
    Code {
        offset,
        len: b.len().try_into().unwrap(),
    }
}
pub fn cases() {
    let mut b = PlanBuilder::new(0, 1);
    let number = b.primitive(TypeKind::Number);
    let items = b.list(number);
    let page = b.record("Page", &[("other", number), ("items", items)]);
    let pages = b.list(page);
    let mut a = Asm::new();
    a.load_param(0);
    let param = b.code(a);
    let zero = b.constant(&Value::Number(0.0));
    b.slot("a", number, zero);
    let resource = b.resource("feed", "fetch", &[param], pages, None);
    b.set_resource_gate(resource, zero);
    b.resource_pages(resource, number, zero, param, 3);
    let mut a = Asm::new();
    let end = a.label();
    a.load_resource(resource)
        .each_item(Opcode::Map, end)
        .load_local(0)
        .field(1)
        .place(end)
        .call(Stdlib::Flat);
    let body = b.code(a);
    b.derive("items", items, body);
    let p = b.plan().clone();
    assert!(page_derive(&p, 0).is_some());
    let mut views = vec![];
    check_view(&mut views, &p);
    for (at, v) in [(0, 6), (5, 49), (6, 15), (11, 1), (14, 0), (17, 0), (18, 4)] {
        let mut q = p.clone();
        q.code.to_mut()[body.offset as usize + at] = v;
        check_view(&mut views, &q);
    }
    for i in 0..6 {
        let mut q = p.clone();
        match i {
            0 => q.derives[0].unsettled = true,
            1 => q.derives[0].owner = Some(ArmsId(0)),
            2 => q.derives[0].ty = pages,
            3 => q.resource_pages.clear(),
            4 => q.derives[0].body.len -= 1,
            _ => {
                q.code.to_mut().push(40);
                q.derives[0].body.len += 1;
            }
        }
        check_view(&mut views, &q);
    }
    write("views.bin", views).unwrap();
    let mut keys = vec![];
    key(&mut keys, &p, param);
    let mut a = Asm::new();
    a.load_slot(SlotsId(0))
        .load_resource(resource)
        .load_slot(SlotsId(0))
        .load_derive(DerivesId(0))
        .pending_resource(resource)
        .load_derive(DerivesId(0));
    let repeated = a.finish();
    let mut q = p.clone();
    let next = replace(&mut q, &repeated);
    key(&mut keys, &q, next);
    q.slots[0].owner = Some(ArmsId(0));
    key(&mut keys, &q, next);
    q.slots[0].owner = None;
    q.derives[0].owner = Some(ArmsId(0));
    key(&mut keys, &q, next);
    for f in Stdlib::ALL {
        let mut q = p.clone();
        let c = replace(&mut q, &[33, f as u8, 40]);
        key(&mut keys, &q, c);
        q.derives[0].body = c;
        let d = replace(&mut q, &[7, 0, 0, 0, 0, 40]);
        key(&mut keys, &q, d);
    }
    for bytes in [
        &[9, 1, 0, 40][..],
        &[9, 2, 0, 40],
        &[33, 255],
        &[6, 0],
        &[7, 99, 0, 0, 0],
        &[10, 0, 0],
        &[11, 0, 0],
        &[47, 0, 0],
        &[54, 0, 0, 0, 0],
        &[46, 1, 0, 0, 0],
        &[34, 0, 0, 0, 0],
        &[255],
    ] {
        let mut q = p.clone();
        let c = replace(&mut q, bytes);
        key(&mut keys, &q, c);
        q.args[q.resources[0].gate.start as usize].expr = c;
        key(&mut keys, &q, zero);
        q.args[q.resources[0].args.start as usize].expr = c;
        key(&mut keys, &q, zero);
    }
    write("keys.bin", keys).unwrap();
    let mut paged = vec![];
    for op in 54..=60 {
        let mut q = p.clone();
        let c = replace(&mut q, &[op, 0, 0, 0, 0, 40]);
        paged.push(op);
        words(&mut paged, &error(q.check_code(c)));
        q.resource_pages.clear();
        words(&mut paged, &error(q.check_code(c)));
    }
    write("paged.bin", paged).unwrap();
}

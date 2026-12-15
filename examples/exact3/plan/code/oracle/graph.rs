use super::{fixtures, words};
use exact_plan::{
    asm::Asm, builder::PlanBuilder, bytecode::*, ArmsId, Code, DerivesId, Plan, PlanError,
    TypeKind, Value,
};
use std::fs::write;

pub fn blob(dst: &mut Vec<u8>, data: &[u8]) {
    words(dst, &[data.len().try_into().unwrap()]);
    dst.extend(data);
}
pub fn projection(dst: &mut Vec<u8>, v: impl IntoIterator<Item = u32>) {
    let v: Vec<_> = v.into_iter().collect();
    words(dst, &[v.len().try_into().unwrap()]);
    words(dst, &v);
}
pub fn rows(dst: &mut Vec<u8>, p: &Plan) {
    projection(
        dst,
        p.derives.iter().flat_map(|r| {
            [
                r.body.offset,
                r.body.len,
                r.owner.map_or(u32::MAX, |o| o.0),
                r.unsettled as _,
                r.ty.0,
            ]
        }),
    );
}
fn walk(dst: &mut Vec<u8>, p: &Plan, body: &[u8]) {
    rows(dst, p);
    blob(dst, &p.code);
    blob(dst, body);
    let ins: Vec<_> = transitive_instructions(p, body).collect();
    words(
        dst,
        &[is_literal(p, body) as _, ins.len().try_into().unwrap()],
    );
    for i in ins {
        match i {
            Ok(i) => {
                words(dst, &[i.pc as _, i.op as _]);
                for v in i.args.into_iter().chain([i.number.to_bits()]) {
                    dst.extend(v.to_le_bytes());
                }
            }
            Err(e) => words(dst, &[e.pc as _, 255]),
        }
    }
}
fn aliases(dst: &mut Vec<u8>, p: &Plan, body: &[u8], frames: &[u32]) {
    rows(dst, p);
    blob(dst, &p.code);
    blob(dst, body);
    projection(dst, p.arms.iter().map(|a| a.region.0));
    projection(dst, frames.iter().copied());
    let (result, owner) = p.read_code(body);
    blob(dst, result);
    words(
        dst,
        &[
            owner.is_some() as _,
            owner.flatten().map_or(u32::MAX, |o| o.0),
        ],
    );
    let trace = std::cell::RefCell::new(Vec::new());
    let result = p.read_code_in(body, frames, |f| {
        trace.borrow_mut().push(*f);
        Some(*f)
    });
    projection(dst, trace.into_inner());
    if let Some((code, frames)) = result {
        words(dst, &[frames.len().try_into().unwrap()]);
        blob(dst, code);
    } else {
        words(dst, &[u32::MAX]);
    }
}
fn order(dst: &mut Vec<u8>, p: &Plan) {
    rows(dst, p);
    blob(dst, &p.code);
    let answer = match p.validate() {
        Ok(()) => [0, 0, 0],
        Err(PlanError::DeriveOrder { row, dependency }) => [3, row, dependency],
        Err(PlanError::BadReference {
            table: "derives",
            field: "owner",
            row,
        }) => [14, row, 0],
        other => panic!("{other:?}"),
    };
    words(dst, &answer);
}
pub fn cases() {
    let mut reads = vec![];
    let mut walks = vec![];
    let mut orders = vec![];
    let mut b = PlanBuilder::new(0, 1);
    let ty = b.primitive(TypeKind::Number);
    let base = b.constant(&Value::Number(1.0));
    let mut row = b.derive("base", ty, base);
    b.set_derive_unsettled(row, None);
    for _ in 1..65 {
        let mut a = Asm::default();
        a.load_derive(row);
        let body = b.code(a);
        row = b.derive("alias", ty, body);
        b.set_derive_unsettled(row, None);
    }
    let mut a = Asm::default();
    a.load_derive(row);
    let reader = b.code(a);
    let p = b.finish().unwrap();
    for body in [
        p.code(reader),
        p.read_code(p.code(reader)).0,
        p.code(p.derives[64].body),
        p.code(base),
    ] {
        aliases(&mut reads, &p, body, &[]);
        walk(&mut walks, &p, body);
    }
    order(&mut orders, &p);
    for dep in [0, 1] {
        let mut b = PlanBuilder::new(0, 1);
        let ty = b.primitive(TypeKind::Number);
        let mut a = Asm::default();
        a.load_derive(DerivesId(dep));
        let code = b.code(a);
        let first = b.derive("first", ty, code);
        b.set_derive_unsettled(first, None);
        let code = b.constant(&Value::Number(1.0));
        let second = b.derive("second", ty, code);
        b.set_derive_unsettled(second, None);
        order(&mut orders, b.plan());
        walk(&mut walks, b.plan(), &[7, 0, 0, 0, 0, 40]);
        assert!(matches!(
            b.finish(),
            Err(PlanError::DeriveOrder { row: 0, .. })
        ));
    }
    let mut p = fixtures::plan();
    let mut cuts = vec![];
    projection(&mut cuts, p.arms.iter().map(|a| a.region.0));
    projection(
        &mut cuts,
        p.regions.iter().map(|r| r.arm.map_or(u32::MAX, |a| a.0)),
    );
    for r in [None, Some(ArmsId(0)), Some(ArmsId(1))] {
        for owner in [None, Some(ArmsId(0)), Some(ArmsId(1))] {
            words(
                &mut cuts,
                &[
                    r.map_or(u32::MAX, |a| a.0),
                    owner.map_or(u32::MAX, |a| a.0),
                    p.frame_cut(r, owner).unwrap_or(u32::MAX),
                ],
            );
        }
    }
    p.derives[0].owner = Some(ArmsId(0));
    order(&mut orders, &p);
    let alias = [7, 0, 0, 0, 0, 40];
    aliases(&mut reads, &p, &alias, &[0, 1]);
    walk(&mut walks, &p, &alias);
    p.derives[0].unsettled = true;
    for frames in [&[0, 1, 0, 3, 4][..], &[2, 4], &[]] {
        aliases(&mut reads, &p, &alias, frames);
    }
    p.derives.push(p.derives[0].clone());
    p.derives[1].body = Code { offset: 0, len: 1 };
    for body in [
        &[][..],
        &[250],
        &[1],
        &[7, 0, 0, 0, 0, 7, 1, 0, 0, 0, 7, 0, 0, 0, 0, 40],
        &[7, 9, 0, 0, 0, 40],
        &[3, 4, 5, 1, 0, 40],
        &[40, 41, 0],
        &[6, 0, 0, 0, 0, 40],
    ] {
        walk(&mut walks, &p, body);
    }
    write("reads.bin", reads).unwrap();
    write("walks.bin", walks).unwrap();
    write("orders.bin", orders).unwrap();
    write("cuts.bin", cuts).unwrap();
    let mut nums = vec![];
    let mut seed = 0xabcdef4608a3u64;
    let input = [
        0.,
        -0.,
        -3.5,
        42.,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
    ];
    for n in input.into_iter().chain((0..32).map(|_| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        f64::from_bits(seed)
    })) {
        nums.extend(n.to_bits().to_le_bytes());
        blob(
            &mut nums,
            js_number_literal(n).unwrap_or_default().as_bytes(),
        );
        blob(&mut nums, js_number_expr(n).as_bytes());
    }
    write("nums.bin", nums).unwrap();
}

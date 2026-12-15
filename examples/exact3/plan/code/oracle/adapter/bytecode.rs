use plan_code_k as k;
pub(crate) fn rows(p: &Plan) -> Vec<u32> {
    p.derives
        .iter()
        .flat_map(|d| {
            [
                d.body.offset,
                d.body.len,
                d.owner.map_or(u32::MAX, |id| id.0),
                d.unsettled as u32,
                d.ty.0,
            ]
        })
        .collect()
}
pub(crate) fn pages(p: &Plan) -> Vec<u32> {
    p.resource_pages.iter().map(|r| r.resource.0).collect()
}
fn resources(p: &Plan) -> Vec<u32> {
    p.resources
        .iter()
        .flat_map(|r| [r.ty.0, r.args.start, r.args.len, r.gate.start, r.gate.len])
        .collect()
}

fn unpack(w: &[u64]) -> Instruction {
    Instruction {
        pc: w[0] as _,
        op: Opcode::from_wire(w[1] as _).unwrap(),
        args: [w[2], w[3], w[4]],
        number: f64::from_bits(w[5]),
    }
}
pub fn decode(r: &mut Reader<'_>) -> Result<Instruction, DecodeError> {
    let pc = r.position();
    let mut dst = [0; 6];
    let bytes = r.clone().bytes(r.remaining()).unwrap();
    let status = k::plan_code_decode(bytes, 0, &mut dst).unwrap();
    r.bytes(dst[0] as _).unwrap();
    if status != 0 {
        return Err(DecodeError { pc });
    }
    dst[0] = pc as _;
    Ok(unpack(&dst))
}
pub fn instructions(code: &[u8]) -> impl Iterator<Item = Result<Instruction, DecodeError>> + '_ {
    let mut cursor = [0; 2];
    core::iter::from_fn(move || {
        let mut dst = [0; 6];
        match k::plan_code_iter(code, &mut cursor, &mut dst).unwrap() {
            0 => None,
            1 => Some(Ok(unpack(&dst))),
            2 => Some(Err(DecodeError { pc: dst[0] as _ })),
            _ => unreachable!(),
        }
    })
}
fn project(p: &Plan, data: &[u8], derive: Option<usize>) -> Option<PageProjection> {
    let types: Vec<_> = p
        .types
        .iter()
        .flat_map(|t| {
            [
                t.kind as u32,
                t.elem.map_or(u32::MAX, |e| e.0),
                t.fields.start,
                t.fields.len,
            ]
        })
        .collect();
    let fields: Vec<_> = p.fields.iter().map(|f| f.ty.0).collect();
    let mut dst = [0; 4];
    let ok = k::plan_code_project(
        data,
        derive.is_some(),
        derive.unwrap_or(0).try_into().ok()?,
        &rows(p),
        &pages(p),
        &resources(p),
        &types,
        &fields,
        &mut dst,
    )
    .unwrap();
    assert!(ok <= 1, "invalid page projection reference");
    (ok == 1).then_some(PageProjection {
        resource: dst[0] as _,
        field: dst[1] as _,
        item: TypesId(dst[2]),
        pc: dst[3] as _,
    })
}
pub fn page_projection(p: &Plan, body: &[u8]) -> Option<PageProjection> {
    project(p, body, None)
}
pub fn page_derive(p: &Plan, index: usize) -> Option<PageProjection> {
    project(p, &p.code, Some(index))
}
pub fn transitive_instructions<'a>(
    p: &'a Plan,
    body: &'a [u8],
) -> impl Iterator<Item = Result<Instruction, DecodeError>> + 'a {
    let rows = rows(p);
    let mut dst = Vec::new();
    let n = k::plan_code_walk_export(&rows, &p.code, body, &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.resize(n as usize * 6, 0);
    assert_eq!(
        n,
        k::plan_code_walk_export(&rows, &p.code, body, &mut dst).unwrap()
    );
    (0..n as usize).map(move |i| {
        let w = &dst[i * 6..];
        if w[1] == 255 {
            Err(DecodeError { pc: w[0] as _ })
        } else {
            Ok(unpack(w))
        }
    })
}
pub fn page_query_key(
    p: &Plan,
    resource: ResourcesId,
    next: crate::Code,
) -> Result<crate::asm::Asm, &'static str> {
    let slots: Vec<_> = p
        .slots
        .iter()
        .map(|s| s.owner.map_or(u32::MAX, |x| x.0))
        .collect();
    let args: Vec<_> = p
        .args
        .iter()
        .flat_map(|a| [a.expr.offset, a.expr.len])
        .collect();
    let rows = rows(p);
    let resources = resources(p);
    let key = |dst: &mut [u8]| {
        k::plan_code_key(
            &p.code,
            &rows,
            &slots,
            &resources,
            &args,
            resource.0,
            next.offset,
            next.len,
            dst,
        )
        .unwrap()
    };
    let n = key(&mut []);
    if n < 0 {
        return Err(match n {
            -1 => "args",
            -2 => "gate",
            -3 => "next_expr",
            _ => panic!("K key storage refused"),
        });
    }
    let mut dst = vec![0; n as usize];
    assert_eq!(key(&mut dst), n);
    Ok(crate::asm::Asm::from_key(&dst))
}
pub fn stdlib_list_stepped(f: Stdlib) -> bool {
    k::plan_code_flags(f as u8).unwrap() & 1 != 0
}
pub fn stdlib_checks_string_extent(f: Stdlib) -> bool {
    k::plan_code_flags(f as u8).unwrap() & 2 != 0
}
pub fn stdlib_returns_option(f: Stdlib) -> bool {
    k::plan_code_flags(f as u8).unwrap() & 4 != 0
}
pub fn js_binary_operator(op: Opcode) -> Option<&'static str> {
    let bytes = k::plan_bytecode_js_binary_operator(op as u8)
        .unwrap()
        .to_le_bytes();
    const TEXT: &str = "+-*/%<=>=";
    let len = bytes.iter().position(|b| *b == 0).unwrap();
    if len == 0 {
        return None;
    }
    let text = core::str::from_utf8(&bytes[..len]).unwrap();
    let at = TEXT.find(text).unwrap();
    Some(&TEXT[at..at + len])
}

fn number(n: f64, literal: bool) -> Option<String> {
    let mut dst = [0; 352];
    let len = k::plan_code_number(n.to_bits(), literal, &mut dst).unwrap();
    if len == -2 {
        return None;
    }
    Some(String::from_utf8(dst[..usize::try_from(len).unwrap()].to_vec()).unwrap())
}
pub fn js_number_literal(n: f64) -> Option<String> {
    number(n, true)
}
pub fn js_number_expr(n: f64) -> String {
    number(n, false).unwrap()
}

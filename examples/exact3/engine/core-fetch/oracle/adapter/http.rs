use super::*;
mod diag {
    include!(concat!(env!("FETCH_OUT"), "/diag/diagnose.rs"));
}
pub(crate) fn request(
    p: &Plan,
    row: &FetchesRow,
    args: &[Value],
    seal: Option<&str>,
) -> Result<HttpRequest, Failure> {
    let (a, errors) = Wire::request_input(p, row, args, seal);
    let mut dst = vec![0; 256];
    let mut tmp = dst.clone();
    let mut t = vec![0; 18 + a.w[17] as usize * 4];
    let code = loop {
        let status = k::fetch_request(&a.w, &a.b, &mut dst, &mut tmp, &mut t).unwrap();
        if status != 1 {
            break status;
        }
        dst.resize(dst.len() * 2, 0);
        tmp.resize(dst.len(), 0)
    };
    if code > 1 {
        if code >= 6 {
            if let Some((_, why)) = errors.iter().find(|x| x.0 == t[6] as usize) {
                return Err(Failure::new("error", why, ""));
            }
        }
        let kind = if matches!(code, 2 | 4) {
            "refused"
        } else {
            "error"
        };
        return Err(Failure::new(
            kind,
            std::str::from_utf8(&dst[..t[0] as usize]).unwrap(),
            "",
        ));
    }
    let string =
        |x: u32, n: u32| String::from_utf8(dst[x as usize..(x + n) as usize].to_vec()).unwrap();
    Ok(HttpRequest {
        method: p.str(row.method).into(),
        url: string(0, t[0]),
        headers: t[10..]
            .chunks_exact(4)
            .take(t[5] as usize)
            .map(|h| (string(h[0], h[1]), string(h[2], h[3])))
            .collect(),
        body: dst[t[1] as usize..t[2] as usize].to_vec(),
    })
}

fn spec(
    p: &Plan,
    ty: TypesId,
    bytes: &mut Vec<u8>,
    ids: &mut std::collections::HashMap<u32, u32>,
) -> u32 {
    if let Some(id) = ids.get(&ty.0) {
        return *id;
    }
    use exact_plan::TypeKind::*;
    let row = p.type_(ty);
    match row.kind {
        Number => bytes.push(2),
        Bool => bytes.push(1),
        Unit => bytes.push(0),
        String if row.fields.len == 0 => bytes.push(3),
        Option | List => {
            let elem = spec(p, row.elem.unwrap(), bytes, ids);
            bytes.push(if row.kind == List { 14 } else { 8 });
            bytes.extend(elem.to_le_bytes());
            if row.kind == List {
                bytes.extend(p.list_maximum(ty).map_or(0, |x| x.get()).to_le_bytes())
            }
        }
        Record | String => {
            let mut fields = Vec::new();
            for f in row.fields.iter() {
                let f = p.field(f);
                let name = p.str(f.name);
                let id = if row.kind == Record {
                    spec(p, f.ty, bytes, ids)
                } else {
                    0
                };
                fields.extend(id.to_le_bytes());
                fields.extend((name.len() as u32).to_le_bytes());
                fields.extend(name.as_bytes());
            }
            bytes.push(if row.kind == Record { 5 } else { 13 });
            bytes.extend(row.fields.len.to_le_bytes());
            bytes.extend(fields)
        }
    }
    let id = ids.len() as u32;
    ids.insert(ty.0, id);
    id
}
fn report(p: &Plan, row: &FetchesRow, ty: TypesId, s: &[u8], page: bool, maximum: u32) -> Failure {
    let mut types = Vec::new();
    let id = if page {
        0
    } else {
        spec(p, ty, &mut types, &mut Default::default())
    };
    let mut dst = vec![0; 256];
    let name = p.str(p.type_(ty).name);
    let source = p.str(p.sources[row.source.0 as usize].name);
    loop {
        let n = diag::fetch_failure(
            &types,
            name.as_bytes(),
            source.as_bytes(),
            p.str(row.pointer).as_bytes(),
            s,
            id,
            p.str(row.body) == "graphql",
            page,
            maximum,
            &mut dst,
        )
        .unwrap() as usize;
        if n > dst.len() {
            dst.resize(n, 0);
            continue;
        }
        let text = |i: usize, j: usize| std::str::from_utf8(&dst[i..j]).unwrap();
        return match dst[0] {
            1 => Failure::new("shape", text(1, n), ""),
            2 => {
                let end = 5 + u32::from_le_bytes(dst[1..5].try_into().unwrap()) as usize;
                Failure::new("error", text(end, n), text(5, end))
            }
            3 => Failure::new("error", text(1, n), ""),
            _ => Failure::unspecified(),
        };
    }
}
pub(crate) fn failure(p: &Plan, row: &FetchesRow, ty: TypesId, s: &[u8]) -> Failure {
    report(p, row, ty, s, false, 0)
}
pub(crate) fn page<const REPORT: bool>(
    p: &Plan,
    row: &FetchesRow,
    ty: TypesId,
    s: &[u8],
    budget: (u64, usize),
) -> Answer {
    let a = apply(p, row, ty, s, None, 16, &[], None, budget);
    match k::fetch_page(a.v, &a.t, REPORT).unwrap() {
        0 => Ok(a.result().unwrap()),
        1 => Err(Failure::page_limit()),
        2 => Err(Failure::unspecified()),
        3 | 5 => Err(report(p, row, ty, s, true, a.t[12] as u32)),
        4 => Err(report(p, row, ty, s, false, 0)),
        _ => unreachable!(),
    }
}

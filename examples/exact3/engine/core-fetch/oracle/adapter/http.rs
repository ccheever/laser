use super::*;
pub(super) mod diag {
    include!(concat!(env!("FETCH_OUT"), "/diag/diagnose.rs"));
}
pub(crate) fn request(
    p: &Plan,
    row: &FetchesRow,
    args: &[Value],
    seal: Option<&str>,
) -> Result<HttpRequest, Failure> {
    let (a, errors) =
        Wire::request_input(p, row, args, seal).map_err(|_| Failure::unspecified())?;
    // Room for the whole request on the first call: an argument byte prints
    // as at most six bytes (\u0001) and a word of a number as at most eight.
    let room = a.b.len().checked_mul(6).and_then(|n| n.checked_add(a.w.len().checked_mul(8)?)).and_then(|n| n.checked_add(256));
    let mut dst = vec![0; room.ok_or_else(Failure::unspecified)?];
    let mut tmp = vec![0; 256];
    // Two order entries per record field; a field row takes six words.
    let mut order = vec![0u32; a.w.len() / 3 + 64];
    let t_len = wire::end(18, a.w[17] as usize * 4).map_err(|_| Failure::unspecified())?;
    let mut t = vec![0; t_len];
    let code = loop {
        let status =
            k::fetch_request(&a.w, &a.b, &mut dst, &mut tmp, &mut order, &mut t).unwrap();
        if status != 1 {
            break status;
        }
        dst.resize(
            wire::end(dst.len(), dst.len()).map_err(|_| Failure::unspecified())?,
            0,
        );
        tmp.resize(
            wire::end(tmp.len(), tmp.len()).map_err(|_| Failure::unspecified())?,
            0,
        );
        order.resize(
            wire::end(order.len(), order.len()).map_err(|_| Failure::unspecified())?,
            0,
        )
    };
    if code == 9 {
        // K refused parameter t[6] for its shape; the text is js/value's.
        return Err(match errors.iter().find(|x| x.0 == t[6] as usize) {
            Some((_, why)) => Failure::new("error", why, ""),
            None => Failure::unspecified(),
        });
    }
    if code > 1 {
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

// Transport only. Intern before visiting children so recursive plan rows
// reach the K cycle/depth checks. Index zero is always the root.
pub(super) fn spec(p: &Plan, ty: TypesId) -> Result<Vec<u8>, wire::WireError> {
    use exact_plan::TypeKind::*;
    let mut ids = std::collections::HashMap::from([(ty.0, 0u32)]);
    let mut queue = vec![ty];
    let mut bytes = Vec::new();
    let mut at = 0;
    while at < queue.len() {
        let ty = queue[at];
        at += 1;
        let mut intern = |child: TypesId| -> Result<u32, wire::WireError> {
            if child.0 as usize >= p.types.len() {
                return Ok(child.0);
            }
            let index = u32::try_from(queue.len())?;
            Ok(*ids.entry(child.0).or_insert_with(|| {
                queue.push(child);
                index
            }))
        };
        let Some(row) = p.types.get(ty.0 as usize) else {
            continue;
        };
        match row.kind {
            Number => bytes.push(2),
            Bool => bytes.push(1),
            Unit => bytes.push(0),
            String if row.fields.len == 0 => bytes.push(3),
            Option | List => {
                let Some(elem) = row.elem else {
                    bytes.push(16);
                    continue;
                };
                bytes.push(if row.kind == List { 14 } else { 8 });
                bytes.extend(intern(elem)?.to_le_bytes());
                if row.kind == List {
                    bytes.extend(p.list_maximum(ty).map_or(0, |x| x.get()).to_le_bytes())
                }
            }
            Record | String => {
                let start = row.fields.start as usize;
                let Some(rows) = p.fields.get(start..start + row.fields.len as usize) else {
                    bytes.push(15);
                    continue;
                };
                bytes.push(if row.kind == Record { 5 } else { 13 });
                bytes.extend(row.fields.len.to_le_bytes());
                for f in rows {
                    let child = if row.kind == Record { intern(f.ty)? } else { 0 };
                    bytes.extend(child.to_le_bytes());
                    if let Some(name) = p.strings.get(f.name.0 as usize) {
                        wire::end(bytes.len(), wire::end(4, name.len())?)?;
                        bytes.extend(u32::try_from(name.len())?.to_le_bytes());
                        bytes.extend(name.as_bytes());
                    } else {
                        bytes.extend(u32::MAX.to_le_bytes());
                    }
                }
            }
        }
    }
    wire::end(0, bytes.len())?;
    Ok(bytes)
}
fn report(p: &Plan, row: &FetchesRow, ty: TypesId, s: &[u8], page: bool, maximum: u32) -> Failure {
    let types = if page {
        Vec::new()
    } else if let Ok(spec) = spec(p, ty) {
        spec
    } else {
        return Failure::unspecified();
    };
    let Ok(graphql) = k::fetch_graphql(p.str(row.body).as_bytes()) else {
        return Failure::unspecified();
    };
    // An absent root row reaches K as an empty spec and its raw index, so
    // js/value writes the unavailable-row message.
    let id = if types.is_empty() && !page { ty.0 } else { 0 };
    let mut dst = vec![0; 256];
    let name = p.types.get(ty.0 as usize).map_or("", |row| p.str(row.name));
    let source = p.str(p.sources[row.source.0 as usize].name);
    loop {
        let Ok(n) = diag::fetch_failure(
            &types,
            name.as_bytes(),
            source.as_bytes(),
            p.str(row.pointer).as_bytes(),
            s,
            id,
            graphql,
            page,
            maximum,
            &mut dst,
        ) else {
            return Failure::unspecified();
        };
        let n = n as usize;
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
    let hook = k::fetch_hook(REPORT, false, true, 2).unwrap();
    match k::fetch_page(a.v, &a.t, hook == 5).unwrap() {
        0 => Ok(a.result().unwrap()),
        1 => Err(Failure::page_limit()),
        2 => Err(Failure::unspecified()),
        3 | 5 => Err(report(
            p,
            row,
            ty,
            s,
            true,
            u32::try_from(a.t[12]).map_err(|_| Failure::unspecified())?,
        )),
        4 => Err(report(p, row, ty, s, false, 0)),
        _ => unreachable!(),
    }
}

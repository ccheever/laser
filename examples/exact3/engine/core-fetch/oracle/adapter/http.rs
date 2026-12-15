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
    let source = &p.sources[row.source.0 as usize];
    let name = p.str(source.name);
    let mut a = Wire::new();
    a.reserve(5);
    for (i, s) in [
        name,
        p.str(row.origin),
        p.str(row.method),
        p.str(row.url),
        p.str(row.document),
        p.str(row.body),
        seal.unwrap_or_default(),
    ]
    .iter()
    .enumerate()
    {
        a.range(i * 2, s)
    }
    a.w[14] = seal.is_some() as u32;
    let params: Vec<_> = p.fetch_parts(row.params).map(|(n, _)| n).collect();
    let headers: Vec<_> = p.fetch_parts(row.headers).collect();
    let base = a.reserve(3 * params.len());
    a.w[15] = params.len() as u32;
    a.w[16] = base as u32;
    for (i, n) in params.iter().enumerate() {
        a.range(base + 3 * i, n);
        if let Some(v) = args.get(i) {
            a.w[base + 3 * i + 2] = a.loan(v)
        }
    }
    let head = a.reserve(4 * headers.len());
    a.w[17] = headers.len() as u32;
    a.w[18] = head as u32;
    for (i, (k, v)) in headers.iter().enumerate() {
        a.range(head + 4 * i, k);
        a.range(head + 4 * i + 2, v)
    }
    let n = params.len().min(source.params.len as usize).min(args.len());
    let shape = a.reserve(5);
    let values = a.reserve(5);
    let fields = a.reserve(6 * n);
    let slots = a.reserve(2 * n);
    a.w[19] = shape as u32;
    a.w[20] = values as u32;
    a.w[shape..shape + 5].copy_from_slice(&[7, 0, n as u32, fields as u32, 0]);
    a.w[values..values + 5].copy_from_slice(&[7, slots as u32, n as u32, 0, 0]);
    let mut errors = Vec::new();
    for (i, id) in source.params.iter().take(n).enumerate() {
        let ty = p.source_param(id).ty;
        a.range(fields + 6 * i, params[i]);
        a.w[slots + 2 * i] = a.w[base + 3 * i + 2];
        match Shape::from_plan(p, ty) {
            Ok(s) => a.w[fields + 6 * i + 2] = a.shape(&s, Some((p, ty)), &[]),
            Err(why) => errors.push((i, why)),
        }
    }
    let mut dst = vec![0; 256];
    let mut tmp = dst.clone();
    let mut t = vec![0; 18 + headers.len() * 4];
    let code = loop {
        let status = k::fetch_request(&a.w, &a.b, &mut dst, &mut tmp, &mut t).unwrap();
        if status != 1 {
            break status;
        }
        dst.resize(dst.len() * 2, 0);
        tmp.resize(dst.len(), 0)
    };
    let i = t[6] as usize;
    let error = |msg: String| Err(Failure::new("error", &format!("{name}: {msg}"), ""));
    match code{
  0=>{},
  2=>return Err(Failure::new("refused",&format!("{name}: {}",Plan::MISSING_SERVING_ORIGIN),"")),
  3=>return error("an argument its URL names is not text".into()),
  4=>return Err(Failure::new("refused",&format!("{name}: the kept secret `` its header `{}` names is absent or not granted, so nothing was sent",headers[i].0),"")),
  5=>return error(format!("the header `{}` would have a line break",headers[i].0)),
  _=>{
   if let Some((_,why))=errors.iter().find(|x|x.0==i){return Err(Failure::new("error",why,""))}
   let why=match code{6=>"a value outside its declared shape".into(),7=>"a non-finite number".into(),8=>format!("a record with {} fields where the shape has {}",t[7],t[8]),_=>unreachable!()};
   return error(format!("`{}`: {why}",params[i]))
  }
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
        _ => bytes.push(255),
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
    if a.t[7] == 3 {
        return Err(Failure::page_limit());
    }
    if let Some(v) = a.result() {
        return Ok(v);
    }
    if !REPORT {
        return Err(Failure::unspecified());
    }
    Err(report(p, row, ty, s, true, a.t[12] as u32))
}

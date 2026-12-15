use exact_plan::Plan;
pub use exact_plan_observe::k;

pub fn width(n: usize) -> u32 {
    n.try_into().expect("wait projection exceeds u32")
}

pub fn table<'a>(items: impl ExactSizeIterator<Item = &'a str>) -> Vec<u8> {
    let header = 4 * (items.len() + 1);
    let mut bytes = vec![0; header];
    for (i, s) in items.enumerate() {
        let end = width(bytes.len()).to_le_bytes();
        bytes[i * 4..i * 4 + 4].copy_from_slice(&end);
        bytes.extend(s.as_bytes());
    }
    let end = width(bytes.len()).to_le_bytes();
    bytes[header - 4..header].copy_from_slice(&end);
    bytes
}
pub fn derives(p: &Plan) -> Vec<u8> {
    table(p.derives.iter().map(|d| p.str(d.name)))
}
pub fn slots(p: &Plan) -> Vec<u8> {
    table(p.slots.iter().map(|s| p.str(s.name)))
}
pub fn strings(names: &[String]) -> Vec<u8> {
    table(names.iter().map(String::as_str))
}
pub fn code(p: &Plan) -> (Vec<u32>, Vec<u8>) {
    let mut rows = vec![];
    let mut pool = vec![];
    for d in &p.derives {
        let body = p.code(d.body);
        rows.extend([
            width(pool.len()),
            width(body.len()),
            d.owner.map_or(u32::MAX, |id| id.0),
            d.unsettled as u32,
            d.ty.0,
        ]);
        pool.extend(body);
    }
    (rows, pool)
}
pub fn output(
    mut call: impl FnMut(&mut [u8]) -> Result<u64, k::LaserError>,
) -> Result<(u32, Vec<u8>), String> {
    let mut bytes = vec![0; 128];
    loop {
        let r = call(&mut bytes).map_err(|e| format!("wait projection trapped {e:?}"))?;
        let n = r as u32;
        match r >> 32 {
            0 => return Ok((n, bytes)),
            1 if n as usize > bytes.len() => bytes.resize(n as usize, 0),
            1 => return Err("wait scratch unavailable".into()),
            5 => return Err(String::from_utf8(bytes[..n as usize].to_vec()).unwrap()),
            _ => return Err("malformed wait projection".into()),
        }
    }
}
pub fn text(call: impl FnMut(&mut [u8]) -> Result<u64, k::LaserError>) -> Result<String, String> {
    let (n, mut v) = output(call)?;
    v.truncate(n as usize);
    Ok(String::from_utf8(v).unwrap())
}

pub fn decode(bytes: &[u8]) -> Result<Plan, String> {
    Plan::ses_decode(
        exact_plan_observe::image::plan_adapter_decode,
        bytes,
        None,
        exact_plan::table_id::ALL_MASK,
        0,
        "",
    )
    .map_err(|e| e.to_string())
}
pub fn encode(plan: &Plan) -> Vec<u8> {
    exact_plan::codec_k::image(plan, false, exact_plan_observe::image::plan_adapter_image).0
}

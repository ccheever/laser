use super::{call, pa_surface, pa_values, wire};
use exact_data_seam::DataError;
use exact_plan::{Plan, ResourcesRow, TypesId, Value};
pub fn oversize(n: usize) -> String {
    String::from_utf8(call(pa_values, 5, &(n as u64).to_le_bytes())).unwrap()
}
pub fn surface_name<'a>(p: &'a Plan, r: &ResourcesRow) -> Option<&'a str> {
    let mut s = wire::pack(p, 0);
    wire::resource(&mut s, r);
    let id = super::word(&call(pa_values, 4, &s)) as u32;
    (id != u32::MAX).then(|| p.str(exact_plan::StrId(id)))
}
pub fn keep_signature(p: &Plan, t: TypesId) -> Option<Value> {
    super::value(&call(pa_values, 3, &wire::pack(p, t.0)))
}
fn run(p: &Plan, t: TypesId, text: &str, op: u32) -> Result<Value, String> {
    let mut s = wire::pack(p, t.0);
    s.extend(text.as_bytes());
    let d = call(pa_surface, op, &s);
    if d[0] == 0 {
        Ok(super::value(&d[1..]).unwrap())
    } else {
        Err(String::from_utf8(d[1..].to_vec()).unwrap())
    }
}
pub fn decode(p: &Plan, t: TypesId, text: Option<&str>) -> Result<Value, String> {
    run(p, t, text.unwrap_or_default(), text.is_some() as u32)
}
pub fn decode_published(p: &Plan, t: TypesId, text: &str) -> Result<Value, String> {
    run(p, t, text, 2)
}
pub fn answer(
    p: &Plan,
    records: &std::collections::BTreeMap<String, String>,
    i: usize,
) -> Result<Value, DataError> {
    let mut s = wire::pack(p, i.try_into().unwrap());
    for (k, v) in records {
        super::put(&mut s, k);
        super::put(&mut s, v)
    }
    let d = call(pa_surface, 3, &s);
    match d[0] {
        0 => Ok(super::value(&d[1..]).unwrap()),
        1 => Err(DataError::Unavailable(
            String::from_utf8(d[1..].into()).unwrap(),
        )),
        2 => Err(DataError::BadArguments(
            String::from_utf8(d[1..].into()).unwrap(),
        )),
        _ => unreachable!(),
    }
}

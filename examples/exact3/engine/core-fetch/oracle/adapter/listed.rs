use super::*;
pub const fn listing(link: FetchLink, reply: FetchReply) -> FetchLink {
    FetchLink { reply, ..link }
}
pub fn listed(
    p: &Plan,
    row: &FetchesRow,
    ty: TypesId,
    s: &[u8],
    held: Option<&Value>,
    asks: fn(&Plan, u32) -> bool,
) -> Option<Value> {
    let (held, resource) = match held {
        Some(Value::Record(x)) if p.type_(ty).kind == exact_plan::TypeKind::List => {
            (x.first(), x.get(1).and_then(Value::as_number))
        }
        _ => (held, None),
    };
    let a = apply(p, row, ty, s, held, 0, &[], None, (0, 0));
    let v = a.result()?;
    let Some(id) = resource else { return Some(v) };
    let n = a.w[a.v as usize + 2] as usize;
    let mut dst = vec![0; 2 + 4 * n];
    assert_eq!(
        k::fetch_listed(
            &a.w,
            &a.b,
            a.v,
            a.w[3],
            a.t[20] != 0,
            asks(p, id as u32),
            &mut dst
        )
        .unwrap(),
        1
    );
    let list = |at: usize, len: u32| {
        Value::list(
            dst[at..at + len as usize]
                .iter()
                .map(|&x| Value::Number(x as f64))
                .collect(),
        )
    };
    let places = if dst[0] == u32::MAX {
        Value::Unit
    } else {
        list(2, dst[0])
    };
    let mut landing = vec![v, places, held?.clone(), Value::Number(id)];
    if dst[1] != u32::MAX {
        landing.push(list(2 + n, dst[1]))
    }
    Some(Value::record(landing))
}
#[cfg(test)]
pub(crate) mod tests;

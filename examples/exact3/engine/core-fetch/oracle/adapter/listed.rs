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
    let mut a = apply(p, row, ty, s, held, 1024, &[], None, (0, 0));
    let mut id = [0];
    match k::fetch_listing_request(&a.w, a.v, a.resource, a.t[7], &mut id).unwrap() {
        0 => return a.result(),
        1 => (),
        _ => return None,
    }
    let answer = asks(p, id[0]);
    let mut tmp = vec![0; wire::end(2, 4 * a.w[a.v as usize + 2] as usize).ok()?];
    loop {
        match k::fetch_landing(
            &mut a.w,
            &a.b,
            a.v,
            a.resource,
            u32::try_from(a.t[21]).ok()?,
            a.t[20] != 0,
            answer,
            &mut tmp,
        )
        .unwrap()
        {
            0 => a.w.resize(wire::end(a.w.len(), a.w.len()).ok()?, 0),
            u32::MAX => return None,
            result => return Some(a.value(result)),
        }
    }
}
#[cfg(test)]
pub(crate) mod tests;

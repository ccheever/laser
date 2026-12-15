use super::Plan;
use crate::kw;

pub(crate) fn send(plan: &Plan, args: &[String]) -> Result<String, String> {
    let docs: std::collections::BTreeMap<_, _> = plan
        .facts
        .worlds
        .bundles
        .iter()
        .map(|(name, delivery)| (name, &delivery.messages))
        .collect();
    let doc = serde_json::to_vec(&docs).unwrap();
    let types: Vec<_> = plan
        .types
        .iter()
        .flat_map(|row| {
            [
                row.kind as u32,
                row.elem.map_or(u32::MAX, |e| e.0),
                row.fields.start,
                row.fields.len,
                0,
            ]
        })
        .collect();
    let fields: Vec<_> = plan.fields.iter().map(|field| field.ty.0).collect();
    let (names, ends) = kw::table(plan.fields.iter().map(|field| plan.str(field.name)));
    let arg = |i: usize| args.get(i).map_or(&[][..], |s| s.as_bytes());
    let mut scratch = vec![0; arg(0).len() + arg(1).len()];
    let mut size = 256;
    loop {
        let mut why = vec![0; size];
        let mut dst = vec![0; size];
        let n = kw::k::web_world_send(
            args.len().try_into().unwrap(),
            arg(0),
            arg(1),
            arg(2),
            arg(3),
            arg(4),
            &doc,
            &types,
            &fields,
            &names,
            &ends,
            &mut scratch,
            &mut why,
            &mut dst,
        )
        .unwrap();
        if n == -1 {
            size = size.checked_mul(2).unwrap();
            continue;
        }
        kw::observed("send");
        if n <= -10 {
            why.truncate((-10 - n).try_into().unwrap());
            return Err(String::from_utf8(why).unwrap());
        }
        dst.truncate(n.try_into().unwrap());
        return Ok(String::from_utf8(dst).unwrap());
    }
}

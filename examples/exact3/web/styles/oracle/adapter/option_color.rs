use crate::{plan::Plan, webstyles_k as k};
use exact_plan::StrId;

pub(crate) fn payload<'a>(plan: &'a Plan, id: u32) -> Result<Option<&'a str>, String> {
    let mut slot = [plan.slots.len() as u32, 255, 255, 0, 0, 0];
    let mut ends = vec![];
    let mut bytes = vec![];
    if let Some(s) = plan.slots.get(id as usize) {
        let t = plan.type_(s.ty);
        slot[1] = t.kind as u32;
        slot[2] = t.elem.map_or(255, |e| plan.type_(e).kind as u32);
        slot[3] = s.owner.is_some() as u32;
        slot[4] = s.late as u32;
        slot[5] = s.persist as u32;
        bytes.extend_from_slice(plan.code(s.init));
        ends.push(bytes.len().try_into().unwrap());
        for a in &plan.actions {
            bytes.extend_from_slice(plan.code(a.body));
            ends.push(bytes.len().try_into().unwrap());
        }
    }
    let mutations: Vec<_> = plan.mutations.iter().map(|m| m.slot.0).collect();
    let result = k::web_styles_payload(
        id,
        &slot,
        &mutations,
        &plan.facts.visit_restored_slots.borrow(),
        &ends,
        &bytes,
    )
    .unwrap();
    match result {
        -1 => Ok(None),
        -2 => {
            let mut dst = [0; 160];
            let n = k::web_styles_option_error(&mut dst).unwrap();
            Err(String::from_utf8(dst[..n as usize].to_vec()).unwrap())
        }
        id => Ok(Some(plan.str(StrId(id.try_into().unwrap())))),
    }
}

use crate::plan::Plan;
use std::collections::BTreeMap;
pub(crate) fn slots<'a>(plan: &'a Plan) -> &'a BTreeMap<usize, u32> {
    let a = super::admission::for_plan(plan);
    let maps = [&a.fields, &a.frozen];
    let handle = super::k::web_control_maps(0, 1, a.interactive as u32, 1, 2).unwrap();
    maps[handle as usize - 1]
}

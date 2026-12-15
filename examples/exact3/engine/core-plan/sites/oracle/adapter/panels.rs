use crate::sites_abi::plan;
use exact_plan::Plan;
pub fn native_bar(p: &Plan) -> u32 {
    plan(p, 1)
}
pub fn tabs(p: &Plan) -> u32 {
    plan(p, 2)
}
pub(super) fn deferred(p: &Plan) -> usize {
    plan(p, 3) as usize
}

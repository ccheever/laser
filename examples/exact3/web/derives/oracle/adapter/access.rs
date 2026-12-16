use crate::{
    derives_k as k,
    plan::Plan,
    shared_plan_view::{code, pack},
};
use exact_plan::{Code, Opcode};
use std::collections::BTreeSet;

fn run_walk(plan: &Plan, roots: Vec<Code>, mode: u32, op: Opcode, seeds: &[u32]) -> Vec<u64> {
    let roots: Vec<_> = roots.into_iter().map(pack).collect();
    let view = code(plan);
    let mut ends = vec![0; plan.resources.len()];
    let mut one = vec![0; 16];
    let mut ranges = vec![0; 64];
    loop {
        let n = k::web_derives_resources(
            &view.resources,
            &view.args,
            &view.pages,
            &mut one,
            &mut ranges,
            &mut ends,
        )
        .unwrap();
        if n == -1 {
            one.resize(one.len().checked_mul(2).unwrap(), 0);
            ranges.resize(ranges.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        ranges.truncate(n.try_into().expect("invalid resource tables"));
        break;
    }
    let mut stack = vec![0; roots.len() + seeds.len() + 16];
    let mut dst = vec![0; 64];
    loop {
        let n = k::web_active_walk(
            mode,
            op as u32,
            view.router,
            &plan.code,
            &roots,
            &view.derives,
            &ranges,
            &ends,
            &view.init,
            seeds,
            &mut stack,
            &mut dst,
        )
        .unwrap();
        if n == -1 {
            stack.resize(stack.len().checked_mul(2).unwrap(), 0);
            dst.resize(dst.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        dst.truncate(n.try_into().expect("invalid plan bytecode"));
        return dst;
    }
}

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
            assert!(one.len().min(ranges.len()) < u32::MAX as usize, "K slice range exhausted");
            if let Some(next) = crate::leaf_updates::larger(one.len()) { one.resize(next, 0); }
            if let Some(next) = crate::leaf_updates::larger(ranges.len()) { ranges.resize(next, 0); }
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
            assert!(stack.len().min(dst.len()) < u32::MAX as usize, "K slice range exhausted");
            if let Some(next) = crate::leaf_updates::larger(stack.len()) { stack.resize(next, 0); }
            if let Some(next) = crate::leaf_updates::larger(dst.len()) { dst.resize(next, 0); }
            continue;
        }
        dst.truncate(n.try_into().expect("invalid plan bytecode"));
        return dst;
    }
}

//! @ref LLP 0047.010.000#two-implementations — explain a rejected
//! scheduling choice. Never use this observation to admit a body.
use super::{Op, flow};
use std::collections::VecDeque;

// Find an entry path, or a nonempty cycle when from == to. Stop
// before crossing the parent step if the caller excluded it.
fn route(ops: &[Op], from: usize, to: usize, exclude: Option<usize>) -> Option<Vec<usize>> {
    let mut previous = vec![None; ops.len()];
    previous[from] = Some(from);
    let mut queue = VecDeque::from([from]);
    while let Some(pc) = queue.pop_front() {
        for (_, next) in flow::successors(ops[pc], pc) {
            if Some(next) == exclude || next >= ops.len() {
                continue;
            }
            if next == to {
                let mut path = vec![to, pc];
                let mut at = pc;
                while at != from {
                    at = previous[at]?;
                    path.push(at);
                }
                path.reverse();
                return Some(path);
            }
            if previous[next].is_none() {
                previous[next] = Some(pc);
                queue.push_back(next);
            }
        }
    }
    None
}

// A first load must cross the parent step. Every subsequent load
// must cross it again. Two steps before one load still buy only one.
pub(super) fn unpaid_path(ops: &[Op], debit: usize, init: usize) -> Option<Vec<usize>> {
    if init == 0 {
        return Some(vec![0]);
    }
    if debit != 0
        && let Some(path) = route(ops, 0, init, Some(debit))
    {
        return Some(path);
    }
    let mut path = route(ops, 0, init, None)?;
    let cycle = route(ops, init, init, Some(debit))?;
    path.extend_from_slice(&cycle[1..]);
    Some(path)
}

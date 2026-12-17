//! @ref LLP 0046.046.000#revision — assertions consume the fixed
//! point. They cannot prune any of its edges or establish facts.
mod preserve;
use super::{Op, Point, Region, Width, bit};
use crate::region::{Labels, Result, register};
use std::collections::BTreeSet;

// Remember one store on some path to each point. Start with all
// reachable stores so joining a clean predecessor never erases one.
fn prior_stores(region: &Region, graph: &[Point]) -> Vec<Option<usize>> {
    let mut prior = vec![None; graph.len()];
    let mut todo = vec![];
    for (pc, i) in region.code.iter().enumerate() {
        if graph[pc].incoming.is_some() && matches!(i.op, Op::Memory(m) if !m.load) {
            todo.push((pc, i.line));
        }
    }
    while let Some((pc, line)) = todo.pop() {
        for &(_, to) in &graph[pc].edges {
            if to < graph.len() && prior[to].is_none() {
                prior[to] = Some(line);
                todo.push((to, line));
            }
        }
    }
    prior
}

fn use_line(region: &Region, graph: &[Point], pc: usize, mask: u64) -> usize {
    let mut todo = vec![pc];
    let mut seen = vec![false; graph.len()];
    while let Some(pc) = todo.pop() {
        if pc >= graph.len() || seen[pc] {
            continue;
        }
        seen[pc] = true;
        if graph[pc].reads & mask != 0 {
            return region.code[pc].line;
        }
        if graph[pc].writes & mask == 0 {
            todo.extend(graph[pc].edges.iter().map(|&(_, to)| to));
        }
    }
    unreachable!("a live register has a use before its next definition")
}

pub(super) fn check(
    region: &Region,
    graph: &[Point],
    labels: &Labels,
    claims: &[(usize, &str)],
) -> Result<()> {
    let mut stores = None;
    let mut seen = BTreeSet::new();
    let mut preserved = BTreeSet::new();
    for &(line, claim) in claims {
        if let Some(rest) = claim.strip_prefix("preserve ") {
            preserve::check(region, graph, labels, rest, &mut preserved)
                .map_err(|e| format!("line {line}: {e}"))?;
            continue;
        }
        let (regs, label) = if let Some(label) = claim.strip_prefix("before_store ") {
            (None, label.trim())
        } else {
            let (list, label) = claim
                .strip_prefix("dead ")
                .and_then(|s| s.split_once(" at "))
                .ok_or_else(|| format!("line {line}: expected dead xN, ... at label"))?;
            (Some(list), label.trim())
        };
        let &pc = labels
            .get(label)
            .ok_or_else(|| format!("line {line}: unknown label {label}"))?;
        if graph[pc].incoming.is_none() {
            return Err(format!("line {line}: unreachable label {label}"));
        }
        if let Some(list) = regs {
            for name in list.split(',').map(str::trim) {
                let (r, w) = register(name).map_err(|e| format!("line {line} at {label}: {e}"))?;
                if !matches!(w, Width::X | Width::Q) {
                    return Err(format!(
                        "line {line}: name the whole register x{r} at {label}"
                    ));
                }
                if !seen.insert((pc, Some(r))) {
                    return Err(format!("line {line}: duplicate dead {name} at {label}"));
                }
                if graph[pc].live & bit(r) != 0 {
                    let read = use_line(region, graph, pc, bit(r));
                    return Err(format!(
                        "line {line}: {name} live at {label}, read on line {read}"
                    ));
                }
            }
        } else {
            if !seen.insert((pc, None)) {
                return Err(format!("line {line}: duplicate before_store {label}"));
            }
            let prior = stores.get_or_insert_with(|| prior_stores(region, graph));
            if let Some(store) = prior[pc] {
                return Err(format!(
                    "line {line}: store on line {store} can precede {label}"
                ));
            }
        }
    }
    Ok(())
}

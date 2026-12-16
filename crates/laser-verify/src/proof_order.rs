//! @ref LLP 0043.029.000#dependency-order — indices into immutable IR.
//! Only the two witness lists and their exact reply use this permutation.
use laser_ir::IrModule;

pub(crate) fn positions(module: &IrModule) -> Result<Vec<usize>, String> {
    let n = module.functions.len();
    if !module.closed_calls {
        return Ok((0..n).collect());
    }
    let mut calls = Vec::with_capacity(n);
    for (i, f) in module.functions.iter().enumerate() {
        if f.id.0 as usize != i {
            return Err(format!("invalid local function ID for {}", f.name));
        }
        let mut row = Vec::new();
        for id in crate::contracts::scan_fn_effects_exhaustive(f, module).local_calls {
            let j = id.0 as usize;
            if j >= n {
                return Err(format!("unknown local callee {} in {}", j, f.name));
            }
            row.push(j);
        }
        calls.push(row);
    }
    Ok(schedule(&calls))
}

// Iterative Kosaraju. A long chain of generated helpers must not consume
// the compiler's call stack. Walk roots and neighbors in deterministic order.
fn schedule(calls: &[Vec<usize>]) -> Vec<usize> {
    let n = calls.len();
    if calls
        .iter()
        .enumerate()
        .all(|(i, row)| row.iter().all(|&j| j <= i))
    {
        return (0..n).collect();
    }
    let mut callers = vec![Vec::new(); n];
    let mut seen = vec![false; n];
    let mut finish = Vec::with_capacity(n);
    let mut stack = Vec::new();
    for root in 0..n {
        if seen[root] {
            continue;
        }
        seen[root] = true;
        stack.push((root, 0));
        while let Some((i, next)) = stack.pop() {
            if let Some(&j) = calls[i].get(next) {
                callers[j].push(i);
                stack.push((i, next + 1));
                if !seen[j] {
                    seen[j] = true;
                    stack.push((j, 0));
                }
            } else {
                finish.push(i);
            }
        }
    }

    let mut group = vec![None; n];
    let mut groups = Vec::new();
    let mut pending = Vec::new();
    for root in finish.into_iter().rev() {
        if group[root].is_some() {
            continue;
        }
        let id = groups.len();
        groups.push(Vec::new());
        group[root] = Some(id);
        pending.push(root);
        while let Some(i) = pending.pop() {
            for &j in &callers[i] {
                if group[j].is_none() {
                    group[j] = Some(id);
                    pending.push(j);
                }
            }
        }
    }
    // @ref LLP 0043.029.000#cycles — keep even interleaved components
    // in place when moving them would expose no additional dependencies.
    let mut needed = false;
    for (i, row) in calls.iter().enumerate() {
        needed |= row.iter().any(|&j| i < j && group[i] != group[j]);
        groups[group[i].unwrap()].push(i);
    }
    if !needed {
        return (0..n).collect();
    }
    groups.into_iter().rev().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_four_vertex_graphs_preserve_cycle_edges_and_expose_dependencies() {
        const N: usize = 4;
        for bits in 0..1u32 << (N * N) {
            let mut reach = [[false; N]; N];
            let mut calls = vec![Vec::new(); N];
            for i in 0..N {
                for j in 0..N {
                    if bits & (1 << (N * i + j)) != 0 {
                        reach[i][j] = true;
                        calls[i].push(j);
                    }
                }
            }
            for k in 0..N {
                for i in 0..N {
                    for j in 0..N {
                        reach[i][j] |= reach[i][k] && reach[k][j];
                    }
                }
            }
            let order = schedule(&calls);
            assert_eq!(order.len(), N);
            let mut rank = [N; N];
            for (p, &i) in order.iter().enumerate() {
                assert_eq!(rank[i], N);
                rank[i] = p;
            }
            let mut needed = false;
            for i in 0..N {
                for j in 0..N {
                    if !reach[i][j] {
                        continue;
                    }
                    if reach[j][i] {
                        assert_eq!(rank[i] < rank[j], i < j);
                    } else if calls[i].contains(&j) {
                        // A path through a cut edge in an interleaved cycle
                        // imposes no additional constraint on the wire.
                        assert!(rank[j] < rank[i]);
                        needed |= i < j;
                    }
                }
            }
            if !needed {
                assert_eq!(order, [0, 1, 2, 3]);
            }
        }
    }

    #[test]
    fn deep_forward_chain() {
        let mut calls: Vec<_> = (1..50000).map(|j| vec![j]).collect();
        calls.push(vec![]);
        assert!(schedule(&calls).into_iter().eq((0..calls.len()).rev()));
    }
}

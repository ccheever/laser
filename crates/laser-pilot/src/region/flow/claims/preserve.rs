//! @ref LLP 0048.000#revision — identity at a cut, independent of
//! liveness. A bit says this location still carries the whole snapshot.
use super::{Labels, Op, Point, Region, Result, Width, bit, register};
use crate::region::isa::{Logic, N, VECTOR};
use std::collections::BTreeSet;

fn lane(q: usize, i: u32) -> u128 {
    debug_assert!((VECTOR..N).contains(&q) && i < 2);
    1 << (VECTOR + 2 * (q - VECTOR) + i as usize)
}

fn transfer(before: u128, op: Op, writes: u64) -> u128 {
    if let Op::Insert(q, x, i) = op {
        let dst = lane(q, i);
        return (before & !dst) | if before & (1 << x) != 0 { dst } else { 0 };
    }
    // Any W or X write destroys the old X, including address writeback.
    let mut after = before & !u128::from(writes & (bit(VECTOR) - 1));
    const { assert!(N < 64 && VECTOR + 2 * (N - VECTOR) <= 128) };
    let mut vectors = writes & (bit(N) - bit(VECTOR));
    while vectors != 0 {
        let q = vectors.trailing_zeros() as usize;
        after &= !(lane(q, 0) | lane(q, 1));
        vectors &= vectors - 1;
    }
    match op {
        Op::Extract(x, q, i) if before & lane(q, i) != 0 => after | (1 << x),
        Op::Bits(Logic::Or, Width::X, d, a, b) if a == b && before & (1 << a) != 0 => {
            after | (1 << d)
        }
        _ => after,
    }
}

pub(super) fn check(
    region: &Region,
    graph: &[Point],
    labels: &Labels,
    claim: &str,
    seen: &mut BTreeSet<(usize, usize, usize)>,
) -> Result<()> {
    let tokens = claim.split_whitespace().collect::<Vec<_>>();
    let [name, "from", start, "to", end] = tokens.as_slice() else {
        return Err("expected preserve xN from label to label".into());
    };
    let (x, width) = register(name)?;
    if width != Width::X {
        return Err("preserve needs a whole X register".into());
    }
    let resolve = |label: &str| {
        let &pc = labels
            .get(label)
            .ok_or_else(|| format!("unknown label {label}"))?;
        let state = graph
            .get(pc)
            .and_then(|p| p.incoming)
            .ok_or_else(|| format!("unreachable label {label}"))?;
        Ok::<_, String>((pc, state))
    };
    let (src, input) = resolve(start)?;
    let (dst, _) = resolve(end)?;
    if src == dst || !seen.insert((x, src, dst)) {
        return Err(format!("empty or duplicate preserve {claim}"));
    }
    if !input.missing(bit(x), bit(x)).is_empty() {
        return Err(format!("{name} not fully defined at {start}"));
    }

    // None means unvisited. The empty set on entry also handles paths
    // bypassing the source. A fresh snapshot replaces ALL old aliases.
    let original = 1u128 << x;
    let mut at = vec![None; graph.len()];
    at[0] = Some(0);
    let mut todo = vec![0];
    while let Some(pc) = todo.pop() {
        let before = if pc == src { original } else { at[pc].unwrap() };
        let after = transfer(before, region.code[pc].op, graph[pc].writes);
        for &(_, next) in &graph[pc].edges {
            let Some(entry) = at.get_mut(next) else {
                continue;
            };
            let common = Some(entry.map_or(after, |old| old & after));
            if *entry != common {
                *entry = common;
                todo.push(next);
            }
        }
    }
    if at[dst].unwrap_or_default() & original == 0 {
        return Err(format!(
            "{name} from {start} not preserved on every path to {end}"
        ));
    }
    Ok(())
}

// Record public Pages operations directly against the unmodified crate.
// A row has ten little-endian words. Operation, node, input triple,
// presence, and the old or read triple. Offset count operations by 100.
use exact_layout::{FragmentId, NodeKey, Pages, Solver, SpaceId};
use std::io::{BufWriter, Write};

type Root = (SpaceId, Solver, FragmentId);

fn emit(out: &mut impl Write, op: u32, node: NodeKey, input: Root, old: Option<Root>) {
    let present = old.is_some() as u32;
    let (space, solver, fragment) = old.unwrap_or((SpaceId(0), Solver::Block, FragmentId(0)));
    for word in [
        op,
        node.index,
        node.generation,
        input.0 .0,
        input.1 as u32,
        input.2 .0,
        present,
        space.0,
        solver as u32,
        fragment.0,
    ] {
        out.write_all(&word.to_le_bytes()).unwrap();
    }
}

fn main() {
    use Solver::*;
    let mut out = BufWriter::new(std::io::stdout().lock());
    let mut roots = Pages::<Root>::default();
    let mut counts = Pages::<u32>::default();
    let key = |n: u32| NodeKey {
        index: (n / 4).wrapping_mul(0x10000ff),
        generation: [0, 1, 0x80000000, u32::MAX][n as usize % 4],
    };
    let number = |n| (SpaceId(n), Block, FragmentId(0));
    let zero = number(0);
    let ord = |bits: u128| NodeKey {
        index: bits as u32,
        generation: (bits >> 32) as u32,
    };
    for pass in 0..2 {
        for i in 0..68 {
            let node = key(i);
            let input = (
                SpaceId(i ^ pass),
                [Block, Flex, Grid, Table, Sticky, Columns, Shapes, Balance][i as usize % 8],
                FragmentId(i * 7),
            );
            emit(&mut out, 24, node, zero, roots.get(&node).copied());
            emit(&mut out, 20, node, input, roots.insert(node, input));
            if i % 3 == 0 {
                let other = (SpaceId(u32::MAX), Balance, FragmentId(u32::MAX));
                let prior = roots.insert(node, other);
                emit(&mut out, 20, node, other, prior);
                emit(&mut out, 24, node, zero, roots.get(&node).copied());
                emit(
                    &mut out,
                    20,
                    node,
                    prior.unwrap(),
                    roots.insert(node, prior.unwrap()),
                );
            }
            if i % 5 == 0 {
                for _ in 0..2 {
                    emit(&mut out, 23, node, zero, roots.remove(&node));
                }
            }
            emit(&mut out, 24, node, zero, roots.get(&node).copied());
        }
        for (bits, &entry) in roots.iter() {
            emit(&mut out, 27, ord(bits), zero, Some(entry));
        }
        emit(&mut out, 27, key(0), zero, None);
        loop {
            let value = roots.pop();
            emit(&mut out, 26, key(0), zero, value);
            if value.is_none() {
                break;
            }
        }
        for i in 0..68 {
            let node = key(i);
            for _ in 0..=i % 5 {
                let old = counts.get(&node).copied().map(number);
                *counts.get_or_insert_with(node, || 0) += 1;
                emit(&mut out, 120, node, zero, old);
            }
            for _ in 0..i % 4 {
                let old = counts.get(&node).copied().map(number);
                if let Some(n) = counts.get_mut(&node) {
                    *n -= 1;
                    if *n == 0 {
                        counts.remove(&node);
                    }
                }
                emit(&mut out, 123, node, zero, old);
            }
        }
        for (bits, &n) in counts.iter() {
            emit(&mut out, 127, ord(bits), zero, Some(number(n)));
        }
        emit(&mut out, 127, key(0), zero, None);
        loop {
            let value = counts.pop();
            emit(&mut out, 126, key(0), zero, value.map(number));
            if value.is_none() {
                break;
            }
        }
    }
    // The job's ownership check drains reported IDs and sorts any missing
    // references. Use the same exact keys and counts with the stock map.
    let mut owners = exact_layout::no_std_collections::HashMap::<FragmentId, usize>::default();
    let id = |n: u32| FragmentId(n.wrapping_mul(0x9e3779b9));
    let node = |i: FragmentId| NodeKey {
        index: i.0,
        generation: 0,
    };
    for pass in 0..3 {
        for n in 0..24 {
            let item = id(n ^ pass);
            for _ in 0..=n % 5 {
                let prior = owners.get(&item).map(|&v| number(v as u32));
                *owners.entry(item).or_default() += 1;
                emit(&mut out, 220, node(item), zero, prior);
            }
        }
        for n in (0..32).step_by(3) {
            let item = id(n ^ pass);
            let old = owners.remove(&item).map(|v| number(v as u32));
            emit(&mut out, 223, node(item), zero, old);
        }
        let mut missing: Vec<_> = owners.iter().map(|(&item, &count)| (item, count)).collect();
        missing.sort();
        for (item, count) in missing {
            emit(&mut out, 227, node(item), zero, Some(number(count as u32)));
        }
        emit(&mut out, 227, key(0), zero, None);
    }
}

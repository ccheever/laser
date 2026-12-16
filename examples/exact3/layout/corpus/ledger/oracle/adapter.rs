use crate::{document, geometry::Difference, lc as k, property, ranges::Set};
use std::collections::BTreeSet;
pub(crate) fn text(mut size: usize, mut f: impl FnMut(&mut [u8]) -> i64) -> String {
    size = size.min(u32::MAX as usize);
    loop {
        let mut buf = vec![0; size];
        let n = f(&mut buf);
        if n == -1 {
            size = grow(size);
            continue;
        }
        buf.truncate(n.try_into().unwrap());
        return String::from_utf8(buf).unwrap();
    }
}
pub fn shape(n: &document::Node, mode: u32, d: Option<Difference>) -> String {
    let mut t = Tree::default();
    t.push(n, 0);
    let d = d.unwrap_or(Difference {
        node: 0,
        edge: "",
        expected: None,
        actual: None,
    });
    text(
        capacity(capacity(128, 8, t.nodes.len()), 6, t.props.len()),
        |out| {
            k::lc_shape_key(
                &t.nodes,
                &t.props,
                &t.extra,
                mode,
                d.node as u64,
                d.edge.as_bytes(),
                d.expected.is_some() && d.actual.is_some(),
                d.expected.unwrap_or_default(),
                d.actual.unwrap_or_default(),
                out,
            )
            .unwrap()
        },
    )
}
pub fn difference(a: &str, b: &str) -> Option<String> {
    let s = text(capacity(capacity(32, 1, a.len()), 1, b.len()), |o| {
        k::lc_ledger_difference(a.as_bytes(), b.as_bytes(), o).unwrap()
    });
    (!s.is_empty()).then_some(s)
}
pub fn runs(seeds: &BTreeSet<u64>) -> String {
    let a: Vec<_> = seeds.iter().copied().collect();
    text(capacity(64, 12, a.len()), |o| {
        k::lc_ledger_write_seed_runs(&a, o).unwrap()
    })
}
pub fn check_floor(s: Set, a: &[u64], b: &[u64], r: bool) -> Result<(), String> {
    let msg = text(128, |o| {
        k::lc_ledger_check_floor(a, b, s as u32, r, o).unwrap()
    });
    if msg.is_empty() { Ok(()) } else { Err(msg) }
}
pub fn plan(args: &[String], unwind: bool) -> Result<(i32, u64), String> {
    let bytes = |i: usize| args.get(i).map_or(&[][..], |s| s.as_bytes());
    let mut result = [0];
    let mut buf = vec![0; capacity(512, 1, bytes(1).len())];
    let action = k::lc_main_run(
        args.len().try_into().unwrap(),
        bytes(0),
        bytes(1),
        unwind,
        &mut result,
        &mut buf,
    )
    .unwrap();
    assert!(action >= 0);
    if action == 0 {
        buf.truncate(result[0] as usize);
        Err(String::from_utf8(buf).unwrap())
    } else {
        Ok((action, result[0]))
    }
}
pub fn fields(line: &str) -> Result<[&str; 8], String> {
    let mut offsets = [0; 16];
    let err = text(capacity(48, 1, line.len()), |o| {
        k::lc_representatives_fields(line.as_bytes(), &mut offsets, o).unwrap()
    });
    if err.is_empty() {
        Ok(std::array::from_fn(|i| {
            &line[offsets[i * 2] as usize..offsets[i * 2 + 1] as usize]
        }))
    } else {
        Err(err)
    }
}
pub fn verdict(
    engine: &str,
    frames: &str,
    difference: &str,
    actual: Option<&str>,
    key: &str,
    recomputed: &str,
) -> Result<(), String> {
    let msg = text(128, |o| {
        k::lc_representatives_verify(
            engine.as_bytes(),
            frames.as_bytes(),
            difference.as_bytes(),
            actual.unwrap_or_default().as_bytes(),
            actual.is_some(),
            key.as_bytes(),
            recomputed.as_bytes(),
            o,
        )
        .unwrap()
    });
    if msg.is_empty() { Ok(()) } else { Err(msg) }
}

pub fn members(corpus: u32, set: Set, flags: &[u8]) -> Vec<u64> {
    let mut seeds = vec![0; flags.len()];
    let used = k::lc_ledger_members(corpus, set as u32, flags, &mut seeds).unwrap();
    seeds.truncate(used.try_into().unwrap());
    seeds
}

pub fn matched(corpus: crate::ranges::Corpus, set: Set, ledger: &str) -> Result<Vec<u64>, String> {
    let id = crate::ranges::CORPORA
        .iter()
        .position(|c| *c == corpus)
        .unwrap();
    let mut flags = [0; 3000];
    let mut span = [0; 2];
    let status = k::lc_ledger_matched_seeds(
        id as u32,
        set as u32,
        ledger.as_bytes(),
        &mut flags,
        &mut span,
    )
    .unwrap();
    let item = &ledger[span[0] as usize..span[1] as usize];
    match status {
        0 => Ok(members(id as u32, set, &flags)),
        1..=4 => Err(floor_error(id as u32, set, status as u32, item)),
        _ => panic!("bad reverse bridge {status}"),
    }
}

pub(crate) fn bits(node: &document::Node) -> u32 {
    let mut tree = Tree::default();
    tree.push(node, 0);
    let bits = k::lc_ledger_strata(&tree.nodes, &tree.props, &tree.extra).unwrap();
    assert!(bits < 128);
    bits
}
pub fn strata(node: &document::Node) -> [bool; 7] {
    let bits = bits(node);
    std::array::from_fn(|i| bits & (1 << i) != 0)
}
// Buffers are only size hints. Saturate each component before allocating,
// including those sized in words or in multiples of a row count.
pub(crate) fn capacity(base: usize, scale: usize, rows: usize) -> usize {
    base.saturating_add(scale.saturating_mul(rows))
        .min(u32::MAX as usize)
}
pub(crate) fn grow(old: usize) -> usize {
    let n = capacity(0, 2, old);
    assert!(n > old);
    n
}

pub fn observe(
    doc: &document::Node,
    digest: &str,
    outcome: Option<&Outcome>,
    first: u32,
) -> ([u32; 8], Vec<u8>) {
    let (tag, result, reason) = outcome.map(details).unwrap_or((5, [0; 8], ""));
    let mut t = Tree::default();
    t.push(doc, 0);
    let mut row = [0; 8];
    let bytes = text(256, |dst| {
        k::lc_ledger_observe(
            &t.nodes,
            &t.props,
            &t.extra,
            tag,
            result[5] as u32,
            first,
            digest.as_bytes(),
            reason.as_bytes(),
            &mut row,
            dst,
        )
        .unwrap()
    });
    (row, bytes.into_bytes())
}

pub fn notice(
    op: i32,
    set: Set,
    error: Option<&str>,
    state: &mut [u32; 4],
    bytes: &mut Vec<u8>,
) -> usize {
    loop {
        let n = k::lc_ledger_notice(
            op.try_into().unwrap(),
            set as u32,
            error.is_some(),
            error.unwrap_or_default().as_bytes(),
            state,
            bytes,
        )
        .unwrap();
        if n != -1 {
            return n.try_into().unwrap();
        }
        bytes.resize(grow(bytes.len().max(64)), 0);
    }
}

pub fn floor_error(id: u32, set: Set, status: u32, field: &str) -> String {
    text(128, |dst| {
        k::lc_ledger_floor_error(id, set as u32, status, field.as_bytes(), dst).unwrap()
    })
}

pub fn io_message(op: u32, pid: u32, path: &str, error: &str) -> String {
    text(128, |dst| {
        k::lc_ledger_io(op, pid, path.as_bytes(), error.as_bytes(), dst).unwrap()
    })
}

pub fn rejected(code: i32, reason: &str) -> String {
    text(128, |dst| {
        k::lc_ledger_rejected(code as u32, reason.as_bytes(), dst).unwrap()
    })
}

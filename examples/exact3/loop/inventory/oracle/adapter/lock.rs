use crate::inventory::*;
use std::collections::BTreeSet;

#[derive(Clone, Debug)]
pub(crate) struct Graph {
    rows: Vec<u32>,
    keys: Vec<u8>,
    n: u32,
}

pub(crate) fn graph(text: &str) -> Option<Graph> {
    let len = text.len();
    let mut keys = vec![0; len];
    let mut rows = vec![0; len];
    let mut bytes = vec![0; len];
    let mut events = vec![0; (len + 2).saturating_mul(16).min(u32::MAX as usize)];
    let n = lo_inventory_graph(
        text.as_bytes(),
        &mut events,
        &mut bytes,
        &mut keys,
        &mut rows,
    )
    .unwrap();
    assert_ne!(n, -2, "short graph storage");
    Some(Graph {
        rows,
        keys,
        n: n.try_into().ok()?,
    })
}

pub(crate) fn projection(text: &str, names: &BTreeSet<&str>) -> Option<String> {
    project(&graph(text)?, names)
}

pub(crate) fn project(g: &Graph, names: &BTreeSet<&str>) -> Option<String> {
    let mut bytes = Vec::new();
    let mut spans = Vec::new();
    for name in names {
        spans.push((bytes.len() as u64) << 32 | name.len() as u64);
        bytes.extend_from_slice(name.as_bytes());
    }
    let mut seen = vec![0; g.n as usize];
    let mut dst = vec![0; g.keys.len()];
    loop {
        let n = lo_inventory_project(g.n, &g.rows, &g.keys, &bytes, &spans, &mut seen, &mut dst)
            .unwrap();
        if n == -3 {
            panic!("called `Option::unwrap()` on a `None` value");
        }
        let size = usize::try_from(n).ok()?;
        if size <= dst.len() {
            dst.truncate(size);
            return Some(String::from_utf8(dst).unwrap());
        }
        dst.resize(size, 0);
    }
}

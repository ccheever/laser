use exact_scene::{Authored, Kind, NativeViewData, Revision, Snapshot, Table};
use std::collections::{BTreeMap, BTreeSet};

pub fn payload<'a>(s: &'a Snapshot, id: u32) -> (bool, u32, &'a str) {
    let item = s.item(id);
    (
        item.is_some(),
        item.map_or(0, |i| i.node.kind),
        s.row::<NativeViewData>(id).map_or("", |(_, p)| p.as_str()),
    )
}

pub fn loan(
    s: &Snapshot,
    cover: &BTreeSet<u32>,
    rev: Option<&Revision>,
    live: &BTreeSet<u32>,
    flags: &BTreeMap<u32, (bool, bool)>,
    entries: &[(u32, u8)],
) -> (Vec<u32>, Vec<u8>) {
    let mut x = vec![
        Kind::NativeView as u32,
        Table::Entry as u32,
        Table::Covered as u32,
        Table::NativeViewData as u32,
        Table::Node as u32,
        Table::Authored as u32,
        exact_scene::state::DISPLAYNONE,
        0,
        0,
        0,
        live.len() as u32,
        0,
        0,
        0,
        0,
        entries.len() as u32,
        0,
    ];
    let mut ids = live.clone();
    ids.extend(flags.keys().copied());
    ids.extend(entries.iter().map(|e| e.0));
    ids.extend(s.all_reading_order());
    let mut stream: Vec<u32> = live.iter().copied().collect();
    if let Some(r) = rev {
        x[7] = r.entries.len() as u32;
        x[8] = r.covered.len() as u32;
        x[11] = r.native_views.len() as u32;
        x[12] = r.removals.len() as u32;
        x[13] = r.roles.len() as u32;
        x[14] = r.nodes.len() as u32;
        for row in &r.native_views {
            ids.insert(row.node);
            stream.push(row.node);
        }
        for row in &r.removals {
            ids.insert(row.key as u32);
            stream.extend([row.table, row.key as u32]);
        }
        for row in &r.roles {
            ids.insert(row.node);
            stream.push(row.node);
        }
        for row in &r.nodes {
            ids.insert(row.node);
            stream.extend([row.node, row.kind]);
        }
    }
    stream.extend(entries.iter().map(|e| e.0));
    x[9] = ids.len() as u32;
    let mut data = Vec::new();
    let mut edges = Vec::new();
    for id in ids {
        let (present, kind, text) = payload(s, id);
        let children = s.item(id).map_or(&[][..], |i| i.children.as_slice());
        let sent = flags
            .get(&id)
            .map_or(0, |&(inert, covered)| 4 + inert as u32 + 2 * covered as u32);
        let state = s.row::<Authored>(id).map_or(0, |(a, _)| a.state);
        x.extend([
            id,
            present as u32,
            kind,
            s.parent(id).unwrap_or_default(),
            cover.contains(&id) as u32,
            state,
            s.authored_inert(id) as u32,
            sent,
            edges.len() as u32,
            children.len() as u32,
            data.len() as u32,
            text.len() as u32,
        ]);
        edges.extend(children.iter().copied());
        data.extend_from_slice(text.as_bytes());
    }
    x[16] = edges.len() as u32;
    x.extend(stream);
    x.extend(edges);
    (x, data)
}

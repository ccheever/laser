use super::*;
use std::collections::HashMap;
pub fn stack(v: &[(u32, u32)]) -> Vec<u32> {
    v.iter().flat_map(|&(id, g)| [id, g]).collect()
}
pub fn queue(st: &DialogHostState) -> Vec<u32> {
    st.deferred_invokers
        .iter()
        .flat_map(|p| [p.target, p.command])
        .collect()
}
pub fn commanded(s: &Snapshot, id: u32) -> u32 {
    s.row::<Dialog>(id).map_or(0, |(r, _)| r.commanded)
}
pub fn live(s: &Snapshot, id: u32) -> [u32; 4] {
    let item = s.item(id);
    [
        item.is_some() as u32,
        item.map_or(0, |i| i.node.generation),
        commanded(s, id),
        s.inert(id) as u32,
    ]
}
pub fn press(s: &Snapshot, id: u32) -> [u32; 7] {
    let (p, o) = s
        .row::<DialogPart>(id)
        .map_or((0, 0), |(r, _)| (r.part, r.owner));
    let (t, c, cmd) = s.row::<Invocation>(id).map_or((0, 0, 0), |(r, _)| {
        (r.target, commanded(s, r.target), r.command)
    });
    [
        p,
        o,
        commanded(s, o),
        s.row::<Dialog>(o).map_or(0, |(r, _)| r.kind),
        t,
        c,
        cmd,
    ]
}
pub fn scene(
    s: &Snapshot,
    st: &DialogHostState,
    rev: Option<&Revision>,
    whole: bool,
    force: bool,
    tests: Option<&HashMap<u32, String>>,
    prior: &[u8],
) -> (Vec<u32>, Vec<u8>) {
    let mut x = vec![
        0,
        Kind::Text as u32,
        exact_scene::flag::DISABLED,
        0,
        2 * st.open.len() as u32,
        whole as u32,
        force as u32,
        st.projection_dirty as u32,
        prior.len() as u32,
        rev.is_some() as u32,
        0,
        0,
        0,
        0,
        Table::Dialog as u32,
        Table::DialogPart as u32,
        Table::Node as u32,
        crate::MAX_SCENE_DEPTH as u32,
    ];
    let order: BTreeSet<_> = s.all_reading_order().into_iter().collect();
    let mut ids = order.clone();
    ids.extend(st.hidden_roots.iter().copied());
    ids.extend(st.open.iter().map(|p| p.0));
    let mut stream = stack(&st.open);
    if let Some(r) = rev {
        x[10] = r.dialogs.len() as u32;
        x[11] = r.dialogparts.len() as u32;
        for row in &r.dialogs {
            ids.insert(row.node);
            stream.push(row.node);
        }
        x[12] = r.removals.len() as u32;
        for rem in &r.removals {
            ids.insert(rem.key as u32);
            stream.extend([rem.table, rem.key as u32]);
        }
        let old = stream.len();
        stream.extend(r.nodes.iter().map(|row| row.node));
        stream.extend(r.texts.iter().map(|row| row.node));
        stream.extend(r.labels.iter().map(|row| row.node));
        ids.extend(stream[old..].iter().copied());
        x[13] = (stream.len() - old) as u32;
    }
    let mut data = prior.to_vec();
    let mut edges = Vec::new();
    x[0] = ids.len() as u32;
    for id in ids {
        let it = s.item(id);
        let children = it.map_or(&[][..], |i| i.children.as_slice());
        let dlg = s.row::<Dialog>(id);
        let part = s.row::<DialogPart>(id);
        x.extend([
            id,
            it.is_some() as u32,
            it.map_or(0, |i| i.node.generation),
            s.inert(id) as u32,
            it.map_or(0, |i| i.node.flags),
            it.map_or(0, |i| i.node.kind),
            dlg.is_some() as u32,
            commanded(s, id),
            dlg.map_or(0, |(r, _)| r.kind),
            dlg.map_or(0, |(r, _)| r.closedby),
            part.map_or(0, |(r, _)| r.owner),
            part.map_or(0, |(r, _)| r.part),
            part.map_or(0, |(r, _)| r.style),
            s.parent(id).unwrap_or_default(),
            st.hidden_roots.contains(&id) as u32,
            order.contains(&id) as u32,
            edges.len() as u32,
            children.len() as u32,
        ]);
        edges.extend(children.iter().copied());
        if let Some(map) = tests {
            let name = s.name(id).unwrap_or_default();
            for v in [
                dlg.map_or("", |(_, t)| t.as_str()),
                s.row::<Text>(id).map_or("", |(_, v)| v.as_str()),
                &name,
                map.get(&id).map_or("", |v| v.as_str()),
            ] {
                x.extend([data.len() as u32, v.len() as u32]);
                data.extend(v.as_bytes());
            }
        } else {
            x.extend([0; 8]);
        }
    }
    x[3] = edges.len() as u32;
    x.extend(stream);
    x.extend(edges);
    (x, data)
}

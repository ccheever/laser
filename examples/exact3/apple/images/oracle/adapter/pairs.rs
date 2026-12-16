#[cfg(feature = "reports")]
use super::scene;
// Same image-mode packet as the scene port. Offsets are relative to the
// combined child array. No sorted index or lookup callback is requested.
#[cfg(feature = "reports")]
pub(super) fn collect(
    store: &mut super::store::bindings::host::Session,
    held: &scene::Tables,
    r: &scene::Revision,
    parents: &[u32],
) -> Vec<scene::Replace> {
    use super::{k, scene};
    fn count(n: usize) -> u32 {
        u32::try_from(n).unwrap()
    }
    let roles: Vec<_> = r
        .roles
        .iter()
        .flat_map(|row| [row.node, row.role])
        .collect();
    let tables: Vec<_> = r.removals.iter().map(|row| row.table).collect();
    let keys: Vec<_> = r.removals.iter().map(|row| row.key).collect();
    let mut removed = vec![0; keys.len()];
    let mut packet = vec![
        r.header.whole,
        count(parents.len()),
        count(held.items.len()),
        count(r.nodes.len()),
        0,
        0,
        0,
    ];
    packet.extend(parents);
    let mut kids = Vec::<u32>::new();
    for item in &held.items {
        let n = item.node;
        let role = held
            .sides
            .roles
            .get(&u64::from(n.node))
            .map_or(u32::MAX, |(a, _)| a.role);
        packet.extend([
            n.node,
            n.generation,
            n.kind,
            n.flags,
            role,
            count(kids.len()),
            count(item.children.len()),
        ]);
        kids.extend(&item.children);
    }
    let start = packet.len();
    for n in &r.nodes {
        packet.extend([
            n.node,
            n.generation,
            n.kind,
            n.flags,
            0,
            n.children_offset,
            n.children_count,
        ]);
    }
    let len = store
        .pair_rows(
            0,
            &mut packet[start..],
            &roles,
            count(kids.len()),
            &tables,
            &keys,
            scene::Table::Node as u32,
            &mut removed,
        )
        .unwrap();
    packet[4] = len;
    kids.extend(&r.children);
    packet[6] = count(kids.len());
    packet.extend(&removed[..len as usize]);
    packet.extend(kids);
    let mut scratch = vec![0; packet.len() * 2];
    let mut pairs = vec![0; r.nodes.len() * 2];
    let n = k::scene_collect_pairs(
        &packet,
        &[],
        true,
        false,
        0,
        &mut scratch,
        &mut pairs,
        &mut [0; 3],
    )
    .unwrap();
    pairs
        .chunks_exact(2)
        .take(usize::try_from(n).unwrap())
        .map(|pair| scene::Replace::new(pair[0], pair[1]))
        .collect()
}

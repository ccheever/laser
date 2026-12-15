#[cfg(feature = "reports")]
use super::scene;
// Same image-mode packet as the scene port. Offsets are relative to the
// combined child array. No sorted index or lookup callback is requested.
#[cfg(feature = "reports")]
pub(super) fn collect(
    held: &scene::Tables,
    r: &scene::Revision,
    parents: &[u32],
) -> Vec<scene::Replace> {
    use super::{k, scene};
    fn count(n: usize) -> u32 {
        u32::try_from(n).unwrap()
    }
    let removed: Vec<_> = r
        .removals
        .iter()
        .filter(|x| x.table == scene::Table::Node as u32)
        // A scene Node removal packs generation above the node ID.
        // Pairing compares IDs alone, as in scene/src/row_pairs.rs.
        .map(|x| u32::try_from(x.key & u64::from(u32::MAX)).unwrap())
        .collect();
    let mut packet = vec![
        r.header.whole,
        count(parents.len()),
        count(held.items.len()),
        count(r.nodes.len()),
        count(removed.len()),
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
    for n in &r.nodes {
        let role = r
            .roles
            .iter()
            .rev()
            .find(|row| row.node == n.node)
            .map_or(u32::MAX, |row| row.role);
        packet.extend([
            n.node,
            n.generation,
            n.kind,
            n.flags,
            role,
            count(kids.len()).checked_add(n.children_offset).unwrap(),
            n.children_count,
        ]);
    }
    kids.extend(&r.children);
    packet[6] = count(kids.len());
    packet.extend(removed);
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

    use exact_scene::{Replace, Role, Table};
    let word = |n: usize| u32::try_from(n).expect("scene exceeds the K slice limit");
    let mut packet = vec![
        rev.header.whole, word(list_parents.len()), word(held.items.len()),
        word(rev.nodes.len()), 0, 0, 0,
    ];
    packet.extend_from_slice(list_parents);
    let mut kids = Vec::new();
    for item in &held.items {
        let n = item.node;
        let role = held.sides.roles.get(&u64::from(n.node)).map_or(u32::MAX, |(r, _)| r.role);
        packet.extend([n.node, n.generation, n.kind, n.flags, role,
                       word(kids.len()), word(item.children.len())]);
        kids.extend_from_slice(&item.children);
    }
    let base = word(kids.len());
    for n in &rev.nodes {
        let role = rev.roles.iter().rev().find(|r| r.node == n.node).map_or(u32::MAX, |r| r.role);
        packet.extend([n.node, n.generation, n.kind, n.flags, role,
                       base.saturating_add(n.children_offset), n.children_count]);
    }
    let removed = packet.len();
    packet.extend(rev.removals.iter().filter(|r| r.table == Table::Node as u32).map(|r| r.key as u32));
    packet[4] = word(packet.len() - removed);
    kids.extend_from_slice(&rev.children);
    packet[6] = word(kids.len());
    packet.extend(kids);
    // END_PACKET
    let mut scratch = vec![0; packet.len().saturating_mul(2).min(u32::MAX as usize)];
    let mut pairs = vec![0; rev.nodes.len().saturating_mul(2).min(u32::MAX as usize)];
    let mut requests = [0; 5];
    let mut replies = Vec::new();
    let images = Role::named("image").is_some();
    let mut slot = None;
    let mut found = false;
    let mut position = 0;
    loop {
        let count = ce_bindings::ce_collect_core_row_pairs(
            &packet, images, held_rows.is_some(), found, position,
            &mut replies, &mut scratch, &mut pairs, &mut requests,
        ).unwrap();
        match count {
            -2 => {
                slot = held_numbers.id(requests[1]);
                found = slot.is_some();
                continue;
            }
            -4 => {
                let at = held_rows.unwrap().index(slot.take().unwrap());
                found = at.is_some();
                position = at.unwrap_or_default() as u64;
                continue;
            }
            -5 => {
                let next=replies.len().saturating_mul(2).clamp(8,u32::MAX as usize);
                assert!(next>replies.len(),"row-pair reply exceeds the ABI");
                replies.resize(next, 0);
                continue;
            }
            _ => {}
        }
        let count = usize::try_from(count).expect("invalid scene pair loan");
        return pairs[..2 * count].chunks_exact(2).map(|p| Replace::new(p[0], p[1])).collect();
    }

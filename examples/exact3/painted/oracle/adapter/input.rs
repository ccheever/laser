use exact_scene::{
    Authored, ClipRect, ColourRoles, Entry, Font, Heading, Label, Paint, Snapshot, Text, TextColour,
};
use std::collections::HashMap;

pub fn words(buf: &mut Vec<u8>, fields: &[u32]) {
    for x in fields {
        buf.extend(x.to_le_bytes());
    }
}
fn string(pool: &mut Vec<u8>, value: Option<&str>) -> [u32; 2] {
    let pos = u32::try_from(pool.len()).unwrap();
    if let Some(s) = value {
        pool.extend(s.as_bytes());
        [pos, u32::try_from(s.len()).unwrap()]
    } else {
        [pos, u32::MAX]
    }
}
// AArch64 lowers Rust min/max to numeric min/max with ordered signed
// zeros. The x86-64 reference keeps the second operand on equal inputs.
// Portable fixed fixtures exercise both policies separately.
pub fn input(s: &Snapshot) -> (Vec<u8>, Vec<u8>) {
    input_with(s, str::to_owned)
}
pub fn input_with<'a>(s: &'a Snapshot, lend: impl FnMut(&'a str) -> String) -> (Vec<u8>, Vec<u8>) {
    let (mut rows, pool) = fixture_with(s, lend);
    if cfg!(target_arch = "aarch64") && !rows.is_empty() {
        rows[16] |= 2;
    }
    (rows, pool)
}

pub fn fixture(s: &Snapshot) -> (Vec<u8>, Vec<u8>) {
    fixture_with(s, str::to_owned)
}
fn fixture_with<'a>(
    s: &'a Snapshot,
    mut lend: impl FnMut(&'a str) -> String,
) -> (Vec<u8>, Vec<u8>) {
    let ids: Vec<_> = s.tables().items.iter().map(|v| v.node.node).collect();
    let slots: HashMap<_, _> = ids
        .iter()
        .enumerate()
        .map(|(i, &id)| (id, u32::try_from(i).expect("scene index exceeds u32")))
        .collect();
    let cover: std::collections::HashSet<_> = s.cover_roots().collect();
    let entries: HashMap<_, _> = s
        .rows::<Entry>()
        .values()
        .map(|(e, _)| (e.node, e))
        .collect();
    let (mut rows, mut pool) = (vec![], vec![]);
    for id in ids {
        let item = s.item(id).unwrap().node;
        let authored = s.row::<Authored>(id);
        let entry = entries.get(&id);
        let rank = s
            .row::<exact_scene::PaintOrder>(id)
            .map_or(0, |(r, _)| r.rank as u64);
        let text = string(
            &mut pool,
            s.row::<Text>(id)
                .map(|(_, v)| v.as_str())
                .map(&mut lend)
                .as_deref(),
        );
        let label = string(
            &mut pool,
            s.row::<Label>(id)
                .map(|(_, v)| v.as_str())
                .map(&mut lend)
                .as_deref(),
        );
        let heading = s.row::<Heading>(id);
        let font = s.row::<Font>(id);
        let clip = s.row::<ClipRect>(id);
        let flags = [
            cover.contains(&id),
            false,
            false,
            false,
            s.row::<Paint>(id).is_some(),
            font.is_some(),
            heading.is_some(),
            s.row::<TextColour>(id).is_some(),
            clip.is_some(),
        ];
        let mask = flags
            .iter()
            .enumerate()
            .fold(0, |a, (i, &x)| a | ((x as u32) << i));
        words(
            &mut rows,
            &[
                id,
                s.parent(id).map_or(0, |p| slots[&p] + 1),
                authored.map_or(u32::MAX, |(r, _)| r.role),
                item.kind,
                mask,
                item.flags,
                item.x.to_bits(),
                item.y.to_bits(),
                item.width.to_bits(),
                item.height.to_bits(),
                text[0],
                text[1],
                label[0],
                label[1],
                entry.map_or(0, |e| e.presentation),
                heading.map_or(0, |(h, _)| h.level),
                font.map_or(0, |(f, _)| f.size.to_bits()),
                heading.map_or(0, |(h, _)| h.size.to_bits()),
                clip.map_or(0, |(c, _)| c.x.to_bits()),
                clip.map_or(0, |(c, _)| c.y.to_bits()),
                clip.map_or(0, |(c, _)| c.width.to_bits()),
                clip.map_or(0, |(c, _)| c.height.to_bits()),
                rank as u32,
                (rank >> 32) as u32,
                entry.map_or(0, |e| e.modal_group),
            ],
        );
    }
    (rows, pool)
}

pub fn colours(s: &Snapshot) -> Vec<u8> {
    let mut dst = vec![];
    for (v, _) in s.rows::<ColourRoles>().values() {
        words(
            &mut dst,
            &[
                v.node,
                v.background as u32,
                v.top as u32,
                v.right as u32,
                v.bottom as u32,
                v.left as u32,
                v.text as u32,
                v.tint as u32,
                v.symbol_tint as u32,
            ],
        );
    }
    dst
}

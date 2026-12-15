use exact_scene::{ClipRect, Font, Heading, Kind, Label, Paint, Snapshot, Text, TextColour};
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
pub fn input(s: &Snapshot) -> (Vec<u8>, Vec<u8>) {
    let ids = s.all_reading_order();
    let slots: HashMap<_, _> = ids
        .iter()
        .enumerate()
        .map(|(i, &id)| (id, i as u32))
        .collect();
    let order = s.paint_order();
    let (mut rows, mut pool) = (vec![], vec![]);
    for (i, id) in ids.into_iter().enumerate() {
        let item = s.item(id).unwrap().node;
        let kind = Kind::of(item.kind);
        let role = s.role(id);
        let text = string(&mut pool, s.row::<Text>(id).map(|(_, v)| v.as_str()));
        let label = string(&mut pool, s.row::<Label>(id).map(|(_, v)| v.as_str()));
        let heading = s.row::<Heading>(id);
        let font = s.row::<Font>(id);
        let clip = s.row::<ClipRect>(id);
        let flags = [
            s.navigation_covered(id),
            s.inert(id),
            s.takes_input(id),
            role.is_some_and(|r| r.from_content()),
            s.row::<Paint>(id).is_some(),
            font.is_some(),
            heading.is_some(),
            s.row::<TextColour>(id).is_some(),
            clip.is_some(),
            kind.is_some_and(|k| k.drawn_by_role()),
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
                role.map_or(u32::MAX, |r| r as u32),
                kind.map_or(u32::MAX, |k| k.role() as u32),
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
                slots[&order[i]],
                heading.map_or(0, |(h, _)| h.level),
                font.map_or(0, |(f, _)| f.size.to_bits()),
                heading.map_or(0, |(h, _)| h.size.to_bits()),
                clip.map_or(0, |(c, _)| c.x.to_bits()),
                clip.map_or(0, |(c, _)| c.y.to_bits()),
                clip.map_or(0, |(c, _)| c.width.to_bits()),
                clip.map_or(0, |(c, _)| c.height.to_bits()),
            ],
        );
    }
    (rows, pool)
}

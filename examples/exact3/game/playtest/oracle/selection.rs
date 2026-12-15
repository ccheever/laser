use crate::{
    clock::{facts, field},
    emit,
};
use exact_game_core::{InputEvent, InputKind, Player, Tick, ViewId};
use exact_game_data::shared_sort_by;
use exact_game_playtest::*;

include!(concat!(env!("WORK"), "/selection.rs"));

pub fn run(mut snap: LookSnapshot) {
    for (i, s) in snap.seen.iter_mut().enumerate() {
        s.overlay = i % 2 == 1;
    }
    for owner in [
        None,
        Some(snap.seen[0].owner.clone()),
        Some(snap.seen[2].owner.clone()),
    ] {
        for overlay_only in [false, true] {
            for max_entries in [None, Some(0), Some(1)] {
                let filter = LookFilter {
                    owner: owner.clone(),
                    overlay_only,
                    max_entries,
                };
                let wire =
                    crate::wire::pack(&snap, max_entries.unwrap_or(usize::MAX), filter.owner.as_ref());
                let mut row = vec![overlay_only as u8];
                field(&mut row, &wire);
                let mut labeled = snap.clone();
                for (i, s) in labeled.seen.iter_mut().enumerate() {
                    s.rect_px[0] = i as f32;
                }
                for s in select(labeled, &filter).seen {
                    row.extend((s.rect_px[0] as u32).to_le_bytes());
                }
                emit("filter", &row);
            }
        }
    }
    let mut inputs = vec![];
    for (p, name) in [
        (1, "aa"),
        (0, "z"),
        (1, "a"),
        (0, "z"),
        (0, "é"),
        (255, ""),
        (0, "y"),
        (1, "aa"),
    ] {
        let kind = if name == "y" {
            InputKind::Released(name.into())
        } else {
            InputKind::Pressed(name.into())
        };
        inputs.push(InputEvent {
            at: Tick(0),
            player: Player(p),
            kind,
        });
        for player in [0u32, 1, 255, 256] {
            let mut src = vec![];
            let mut offsets = vec![];
            for ev in &inputs {
                offsets.push(u32::try_from(src.len()).unwrap());
                let (tag, name) = match &ev.kind {
                    InputKind::Pressed(n) => (1, n.as_bytes()),
                    _ => (0, &[][..]),
                };
                src.extend([tag, ev.player.0]);
                field(&mut src, name);
            }
            let mut row = player.to_le_bytes().to_vec();
            field(&mut row, &src);
            for (p, name) in held(inputs.clone()) {
                if player < 256 && p as u32 != player {
                    continue;
                }
                let i = inputs
                    .iter()
                    .position(|ev| {
                        ev.player.0 == p && matches!(&ev.kind,InputKind::Pressed(n) if *n==name)
                    })
                    .unwrap();
                row.extend(offsets[i].to_le_bytes());
            }
            emit("actions", &row);
        }
    }
    for mask in 0..16 {
        let mut old = OrderedMap::new();
        let mut now = OrderedMap::new();
        for (i, k) in ["α", "a", "b", "aa"].iter().enumerate() {
            let v = FactValue::Int(i as i64);
            if mask & (1 << i) != 0 {
                old.insert(k.to_string(), v.clone());
            }
            if i != 1 {
                now.insert(
                    k.to_string(),
                    if i % 2 == 0 {
                        v
                    } else {
                        FactValue::Text("text".into())
                    },
                );
            }
        }
        let mut row = vec![];
        field(&mut row, &facts(&old));
        field(&mut row, &facts(&now));
        let prev = (Tick(1), old);
        let d = compute_facts_delta(Some(&prev), &now);
        for (i, (k, _)) in now.iter().enumerate() {
            if d.added.iter().any(|(s, _)| s == k) {
                row.extend((i as u32).to_le_bytes());
            }
            if d.changed.iter().any(|(s, _, _)| s == k) {
                row.extend((i as u32 | 0x40000000).to_le_bytes());
            }
        }
        for k in d.removed {
            let i = prev.1.iter().position(|(s, _)| s == &k).unwrap();
            row.extend((i as u32 | 0x80000000).to_le_bytes());
        }
        emit("delta", &row);
    }
}

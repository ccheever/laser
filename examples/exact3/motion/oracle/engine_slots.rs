// Loaded only by the observer build inside the pinned private slots module.
#[cfg(test)]
mod slot_observer {
    use super::*;
    fn input(code: u8) -> Slot {
        let mut target = Value::ZERO;
        match code {
            1 | 7 => target.x = 1.,
            2 => target.x = -0.,
            3 => target.y = -0.,
            4 => target.oklab = true,
            5 => target.x = 42.25,
            0 | 6 => (),
            _ => unreachable!(),
        }
        let mut slot = Slot::settled(target);
        if code >= 6 {
            slot.live();
        }
        slot
    }
    fn shape(slot: &Slot) -> u8 {
        (0..8)
            .find(|&code| {
                let s = input(code);
                slot.live.is_some() == s.live.is_some()
                    && slot.target.oklab == s.target.oklab
                    && same(slot.target, s.target)
            })
            .unwrap()
    }
    fn event(slots: &mut Slots, node: u64, p: Property, op: u8, code: u8) {
        let key = (node, p);
        let mut removed = 255;
        match op {
            0 => slots.insert(key, input(code)),
            1 => {
                let _ = slots.get_mut(&key);
            }
            2 => {
                removed = slots.remove(&key).as_ref().map_or(255, shape);
            }
            3 => slots.compact(&key),
            4 => slots.remove_node(node),
            5 => slots.trim(),
            6 => {}
            7 => {
                if let Some(slot) = slots.get_mut(&key) {
                    *slot = input(code)
                }
            }
            _ => unreachable!(),
        }
        let entry = slots.get(&key);
        assert_eq!(slots.contains_key(&key), entry.is_some());
        let kind = match entry {
            None => 0,
            Some(_) if slots.entries.contains_key(&key) => 1,
            Some(v) if v.target.x == 0. => 2,
            _ => 3,
        };
        let mut row = Vec::from(node.to_le_bytes());
        row.extend([p as u8, op, code, removed, kind, entry.map_or(255, shape)]);
        row.extend(slots.held(node).to_le_bytes());
        row.extend((slots.len() as u32).to_le_bytes());
        row.extend((slots.entry_count() as u32).to_le_bytes());
        println!(
            "SLOT {}",
            row.iter().map(|v| format!("{v:02x}")).collect::<String>()
        );
    }
    #[test]
    fn capture() {
        let mut slots = Slots::default();
        let p = Property::Opacity;
        // The two large observed identity passes from the engine clock-index test.
        for node in 0..4096 {
            event(&mut slots, node, p, 0, 1)
        }
        for node in 0..4096 {
            event(&mut slots, node, p, 6, 1)
        }
        for node in (0..4096).rev() {
            event(&mut slots, node, p, 4, 1)
        }
        for node in [0, 1, u64::MAX, 1 << 63, 1 << 32, 12] {
            for key in 0..29 {
                let prop = Property::from_slot(key);
                let v = if prop.identity() == Some(Value::scalar(1.)) {
                    1
                } else {
                    0
                };
                for (op, code) in [
                    (6, 0),
                    (0, v),
                    (1, v),
                    (3, v),
                    (0, 5),
                    (0, v),
                    (7, v),
                    (5, v),
                    (0, 2),
                    (0, 3),
                    (0, 4),
                    (0, 6 + v),
                    (2, v),
                    (2, v),
                    (0, v),
                ] {
                    event(&mut slots, node, prop, op, code);
                }
            }
        }
        for node in [1 << 63, 1, 12, 0, u64::MAX, 1 << 32] {
            event(&mut slots, node, p, 4, 0)
        }
        let mut seed = 840717u64;
        for _ in 0..1000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let prop = Property::from_slot((seed >> 17) as u32 % 29);
            event(
                &mut slots,
                (seed >> 12) % 32,
                prop,
                ((seed >> 8) & 7) as u8,
                ((seed >> 29) & 7) as u8,
            );
        }
    }
}

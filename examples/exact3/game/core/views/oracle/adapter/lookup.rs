        let mut rest = name;
        let mut matched = true;
        for page in &self.view.anchors {
            let (part, tail) = rest.split_at(rest.floor_char_boundary(ANCHOR_BYTES));
            let t = &page.table;
            let offset = crate::kv::gc_views_anchor_find(
                t, &page.names, (t.len() / 6) as u32, page.names.len() as u32, part.as_bytes(),
            ).unwrap();
            // The final piece must end on both sides, even for empty names.
            matched &= offset != u32::MAX && page.more == !tail.is_empty();
            if page.more {
                rest = tail;
            } else if matched {
                let f = |i: usize| f32::from_bits(t[offset as usize + i]);
                return Some(Rect { x: f(2), y: f(3), width: f(4), height: f(5) });
            } else {
                rest = name;
                matched = true;
            }
        }
        None

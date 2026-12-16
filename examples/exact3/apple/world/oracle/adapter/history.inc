        let mut rows = [crate::k::AwAnchorRow::default(); MAX_ANCHORS];
        for (dst, a) in rows.iter_mut().zip(&next_anchors) {
            *dst = crate::k::AwAnchorRow {
                id: a.id, visible: u8::from(a.visible), depth: a.depth,
                screen: crate::k::AwScreen { x: a.screen_x, y: a.screen_y },
            };
        }
        match crate::k::aw_history(&mut self.history, &mut self.last_anchors,
                                   &rows[..next_anchors.len()]).unwrap() {
            0 => (),
            1 => {
                *self.anchors_slot.lock().unwrap_or_else(|e| e.into_inner()) = Some(next_anchors);
                woke_side = true;
            }
            _ => unreachable!(),
        }

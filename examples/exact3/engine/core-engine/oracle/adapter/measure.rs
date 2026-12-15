        if !ce_bindings::ce_measure_lookup(
            self.view.status.in_flight(), &self.receiver.refused, target.revision,
        ).unwrap() {
            return Verdict::Dropped;
        }
        let id = self.displayed(target, |scene, t| {
            if !ce_bindings::ce_measure_revision(t.revision, scene.header.revision).unwrap() {
                return false;
            }
            let item = scene.item(t.node);
            ce_bindings::ce_measure_item(
                item.is_some(),
                item.as_ref().map_or(0, |row| row.node.kind),
                exact_scene::Kind::NativeView as u32,
                item.as_ref().map_or(0, |row| row.node.generation as u64),
                t.generation as u64,
            ).unwrap()
        });
        let mut applied = None;
        loop {
            let action = ce_bindings::ce_measure_next(
                id.is_some(), self.session.is_some(), size.0.to_bits(), size.1.to_bits(),
                applied.is_some(), applied.unwrap_or(false),
            ).unwrap();
            match action {
                0 => return Verdict::Dropped,
                1 => return Verdict::AppRefused,
                2 => return Verdict::Ended,
                3 => applied = Some(self.session.as_mut().unwrap()
                    .set_intrinsic_size(id.unwrap(), Some(size)).is_ok()),
                4 => {
                    self.view.status.changed(false);
                    return Verdict::Accepted;
                }
                _ => panic!("bad native measurement request {action}"),
            }
        }
    }


impl Looks {
    // The Rust index is the projection borrowed by instances, row and
    // changes. The birth of a projected row is stable until its removal.
    pub(crate) fn views_replace(
        &mut self,
        layer: &mut crate::layer::host::Session,
        old: &[RowKey],
        new: Vec<Declaration>,
    ) -> (Vec<RowKey>, crate::ViewReport) {
        use crate::views_word::Token;
        let mut keys = Vec::with_capacity(new.len());
        for (key, mut value, _) in new {
            self.prepare(self.serial);
            let slot = self.locate(&key);
            let birth = slot.map_or(self.epoch, |i| self.rows.at(i).born);
            let (kind, word, equal) = match value.as_any().downcast_ref::<Token>() {
                Some(token) => (0, u64::from(token.0), false),
                None => (6, 0, slot.is_some_and(|i| self.rows.at(i).value.same(&*value))),
            };
            let mut out = [0; 2];
            let code = layer.put(0, birth, key.1, self.serial, word, kind, 0, equal, &mut out).unwrap();
            let change = match code {
                5 => Some(Change::Added),
                6 => None,
                7 => Some(Change::Changed),
                _ => panic!("overlay refused {code}"),
            };
            if kind == 0 {
                value = boxed(Token(out[0] as u32));
            }
            // Only project after K has committed this key. Other producer
            // types still require their own clone, empty and drop bodies.
            let mut resolved = if kind == 0 {
                let index = slot.unwrap_or_else(|| self.rows.prepare_insert(key.clone()));
                let spare = match code {
                    5 => Some(boxed(Token(out[0] as u32))),
                    7 if self.rows.at(index).before.is_none() => Some(value.empty()),
                    _ => None,
                };
                Resolved { slot: index, born: out[1], added: code == 5,
                    changed: code == 7, spare, same: Some(code == 6) }
            } else {
                self.prepare_row(&key, &*value, (slot, code == 7, None), None, false)
            };
            if let Some(change) = change {
                self.record(&key, change, RowAt { slot: resolved.slot, born: out[1] });
            }
            self.reserve_publish();
            self.publish(&mut value, &mut resolved, None);
            self.finish_overlay_batch();
            keys.push(key);
        }
        let mut removed = vec![0; old.len()];
        let mut report = [0; 4];
        assert!(layer.finish(0, self.serial, &mut removed, &mut report).unwrap());
        self.prepare(self.serial);
        for &index in &removed[..report[2] as usize] {
            self.remove(&old[index as usize], None, &mut Delta::default());
        }
        self.reserve_publish();
        self.finish_overlay_batch();
        let [added, changed, removed, kept] = report;
        (keys, crate::ViewReport { added, changed, removed, kept })
    }
}

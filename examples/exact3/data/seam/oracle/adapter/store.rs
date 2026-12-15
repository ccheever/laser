impl Store {
    fn apply_k(
        &mut self,
        name: &str,
        value: Option<&str>,
        durable: bool,
    ) -> Result<(), StoreError> {
        let old = self.values.get(name);
        let occ = self.occupancy(name).map_or(0, |o| o as u32 + 1);
        let policy = self.presence_of(name).map_or(0, |p| p.optional as u32 + 1);
        let action = seam_k::seam_store_change(
            self.is_granted(name),
            self.unparsed.is_some(),
            self.presence_capable(),
            policy,
            occ,
            old.is_some(),
            old.map(Vec::as_slice) == value.map(str::as_bytes),
            value.is_none(),
            durable,
        )
        .unwrap();
        match action >> 16 {
            0 => {}
            1 | 2 => return Err(self.refused(name)),
            3 => return Err(StoreError::NotSupported(name.into())),
            _ => unreachable!(),
        }
        if action & 1 != 0 {
            self.remember(name);
            if action & 2 != 0 {
                self.values.insert(name.into(), value.unwrap().into());
            } else {
                self.values.remove(name);
            }
        }
        if action & 8 != 0 {
            let key = format!("{}{name}", Self::PRESENCE);
            self.remember(&key);
            let id = ((action >> 8) & 255) as usize;
            let word = ["", "absent", "plain", "pending", "locked"][id];
            self.values.insert(key, word.as_bytes().to_vec());
        }
        if action & 16 != 0 {
            self.revision += 1;
        }
        if action & 4 != 0 {
            self.writes.push(StoreWrite {
                durable,
                name: name.into(),
                value: value.map(Into::into),
            });
        }
        Ok(())
    }
}

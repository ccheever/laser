        let mut pin = [0;2];
        let count = self.input_log.iter().count();
        if !pt::pt_drive(self.sim.is_paused(), count as u64, self.sim.tick().0, &mut pin).unwrap() {
            return Err(PlaytestError::PausedWorldCannotExportDrive { tick: self.sim.tick() });
        }
        let mut bytes = Vec::new();
        let mut v = [0;16];
        v[..4].copy_from_slice(&[self.seed, self.identity.logic, self.identity.content, count as u64]);
        crate::wire::append(&mut bytes, false, (7, v, &self.args_bytes, &[]));
        for row in self.input_log.iter() {
            crate::wire::append(&mut bytes, true, crate::wire::event(&row.event, Some(row.enqueue.0)));
        }
        v[..2].copy_from_slice(&pin);
        crate::wire::append(&mut bytes, false, (8, v, &[], &[]));
        Ok(bytes)

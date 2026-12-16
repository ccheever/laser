        let mut row = [self.generation() as u64, self.loss.is_some() as u64, 0, 0, 0];
        match bridge::gv_walk_gate(&mut row).unwrap() {
            0 => (),
            1 => return Err("device is live; fix: submit the next frame".into()),
            2 => return Err("Vulkan generation exhausted; fix: open a new device".into()),
            _ => unreachable!(),
        }
        let generation = u32::try_from(row[3]).unwrap();

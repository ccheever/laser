        let mut begin = true;
        loop {
            let mut row = slot.row();
            let now = if begin && slot.paused { ffi::host_time_ns() } else { 0 };
            let left = deadline.saturating_duration_since(Instant::now());
            let action = owner::gm_link_take(&mut row, begin, left.is_zero(), now).unwrap();
            slot.apply(row);
            begin = false;
            match action {
                4 => self.link.resume()?,
                3 => return Err(slot.fault.clone().unwrap()),
                2 => return Ok(slot.pending.take()),
                1 => {
                    slot = self.shared.arrived.wait_timeout(slot, left)
                        .unwrap_or_else(|poisoned| poisoned.into_inner()).0;
                }
                0 => return Ok(None),
                _ => unreachable!(),
            }
        }
    }

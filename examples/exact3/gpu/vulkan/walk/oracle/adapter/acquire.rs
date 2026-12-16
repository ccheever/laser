        let mut q = [0; 16];
        q[0] = completed;
        if let Some((slot, image)) = self.pending {
            q[1] = 1;
            q[2] = slot as u64;
            q[3] = image as u64;
        }
        for (i, slot) in self.slots.iter().enumerate() {
            q[4 + i] = slot.last;
            q[7 + i] = slot.acquired as u64;
        }
        let mut effect = Ok(());
        loop {
            let op = bridge::gv_present_acquire(&mut q).unwrap();
            for (i, slot) in self.slots.iter_mut().enumerate() {
                slot.acquired = q[7 + i] != 0;
            }
            let index = usize::try_from(q[2]).unwrap();
            match op {
                0 => {
                    let image = u32::try_from(q[3]).unwrap();
                    self.pending = Some((index, image));
                    return Ok((index, image, q[15] != 0));
                }
                4 => panic!("fewer than three frames outstanding"),
                5 => return Err(effect.unwrap_err()),
                _ => (),
            }
            let slot = &mut self.slots[index];
            q[11] = op as u64;
            effect = match op {
                1 => cx.wait_wsi(slot.fence.raw),
                2 => cx.reset_wsi(slot.fence.raw),
                3 => {
                    let answer = self.chain.acquire(&mut slot.semaphore, &mut slot.fence);
                    #[cfg(all(test, feature = "surface-tests"))]
                    cx.received(ffi::Point::Acquire, &answer, answer.is_ok_and(|(_, sub)| sub));
                    answer.map(|(image, sub)| {
                        q[13] = image as u64;
                        q[14] = u64::from(sub);
                    })
                }
                _ => panic!("bad K acquisition phase {op}"),
            };
            q[12] = u64::from(effect.is_err());
        }

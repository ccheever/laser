            match gm_detach::gm_pacing_take(
                slot.fault.is_some(), slot.awaiting_resize, slot.pending.is_some()
            ).unwrap() {
                0 => {}
                1 => return Err(slot.fault.as_ref().unwrap().clone()),
                2 => return Ok(slot.pending.take()),
                _ => unreachable!(),
            }

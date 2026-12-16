        if gm_pacing_device::gm_pacing_handoff(s.visible(), false, false, false).unwrap() == 0 {
            return Ok(None);
        }
        let Paced::Link(pacer) = &s.pacing else { unreachable!("checked above") };
        let result = pacer.next(timeout);
        let pending = matches!(result, Ok(Some(_)));
        match gm_pacing_device::gm_pacing_handoff(true, true, pending, result.is_err()).unwrap() {
            2 => {
                let pending = result?.unwrap();
                let update = pending.update;
                s.source = surface::NextDrawable::Paced(pending);
                Ok(Some(update))
            }
            3 => {
                s.stop_link("CAMetalDisplayLink delivered no update in time")?;
                Ok(None)
            }
            4 => {
                let reason = result.err().unwrap();
                s.stop_link("CAMetalDisplayLink faulted").map_err(|stop| format!("{reason}; {stop}"))?;
                Err(reason)
            }
            _ => unreachable!(),
        }
    }

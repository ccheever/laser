        let same = self.lifetime.as_ref() == Some(sim.lifetime());
        let id = self.id(view);
        let seat = self.seats.get(ViewKey(id));
        let published = seat.is_some_and(|s| crate::frame_contract::rc_frame_visible(
            &self.frame_slots, s.frame_ticket, id.0, view.looks().serial()).unwrap());
        let tick = seat.and_then(|s| s.tick);
        let serial = seat.and_then(|s| s.serial);
        let camera = seat.and_then(|s| s.camera);
        let [width, height] = seat.map_or([0; 2], |s| s.pixels);
        match k::rc_frame_admit(same, sim.looks().serial(), self.serial,
            published && tick.is_some() && serial.is_some(), tick.map_or(0, |t| t.0),
            sim.tick().0, serial.unwrap_or_default(), view.looks().serial(),
            camera.is_some(), width, height).unwrap() {
            0 => (),
            255 => crate::refusal::sim_unsynced(),
            256 => crate::refusal::view_unsynced(view.id().0),
            257 => crate::refusal::view_no_camera(),
            258 => crate::refusal::view_empty(width, height),
            _ => unreachable!(),
        }
        let seat = seat.unwrap();
        let camera = camera.unwrap();

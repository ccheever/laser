        use crate::k::*;
        let cues = self.inner.take_haptics();
        let hosted = cues.len() as u64;
        if aw_notify(hosted, 0, false).unwrap() {
            let mut q = self.sides.haptics.lock().unwrap_or_else(|e| e.into_inner());
            let n = aw_cues(q.len() as u64, hosted).unwrap();
            q.extend(cues.into_iter().take(n as usize));
        }
        let mut custom = 0;
        let mut published = false;
        if let (Some(surface), Some(sim)) = (self.surface.as_mut(), self.inner.session().sim()) {
            let json = surface.record(sim);
            let len = json.as_ref().map_or(0, String::len) as u64;
            match aw_refresh(&mut self.publication, json.is_some(), len).unwrap() {
                0 => (),
                1 => { self.pending_record = json; published = true; }
                2 => { self.pending_record = None; published = true; }
                _ => unreachable!(),
            }
            let mut anchors = surface.anchors(sim, self.view_points);
            anchors.truncate(aw_anchors(anchors.len() as u64).unwrap() as usize);
            if anchors != self.last_anchors {
                self.last_anchors = anchors.clone();
                *self.sides.anchors.lock().unwrap_or_else(|e| e.into_inner()) = Some(anchors);
            }
            let cues = surface.take_haptics(sim);
            custom = cues.len() as u64;
            if aw_notify(0, custom, false).unwrap() {
                let mut q = self.sides.haptics.lock().unwrap_or_else(|e| e.into_inner());
                let n = aw_cues(q.len() as u64, custom).unwrap();
                q.extend(cues.into_iter().take(n as usize));
            }
        }
        if aw_notify(hosted, custom, published).unwrap() { (self.sides.wake)(); }

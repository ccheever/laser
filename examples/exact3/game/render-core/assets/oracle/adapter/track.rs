        let mode = if self.tracks_view_geometry() { 2 } else { self.world_views.is_some() as u32 };
        let every = self.fault(RenderFault::TrackingFromEveryGeometry);
        if k::rc_assets_tracking(mode, true, false, every).unwrap() == 2 {
            return;
        }
        let recorded = self.world_views.take();
        let mut views = WorldViews { state: k::RcAssetsWorld { tracking: 1, ..Default::default() }, ..WorldViews::default() };
        for seat in self.seats.keys() {
            let saved = recorded.as_ref().and_then(|views| views.drawn(seat));
            let mut drawn = Vec::new();
            match k::rc_assets_tracking(mode, true, saved.is_some(), every).unwrap() {
                3 => drawn.extend_from_slice(saved.unwrap()),
                4 => {
                    for (p, slot) in self.slots.iter().enumerate() {
                        for g in 0..u32::try_from(slot.registered.geometry.len()).unwrap() {
                            WorldViews::draw(&mut drawn, u32::try_from(p).unwrap(), g, true, false);
                        }
                    }
                }
                _ => unreachable!(),
            }
            views.publish(seat, &drawn, false, false, false, &mut self.counters);
        }

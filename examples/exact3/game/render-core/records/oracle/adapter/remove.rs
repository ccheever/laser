        let spatial = self.observer.spatial_mut();
        let bound = spatial.as_ref().map_or(NONE, |s| s.ids[index as usize]);
        let requests = k::rc_seam_dispatch(
            true, spatial.is_some(), bound, row.record.count.is_some(), row.state.told != 0,
        ).unwrap();
        if requests & 1 != 0 {
            changes.publish(Some(row.part),(row.scope, row.owner.clone(), row.record.pose, PoseUse::Bound(index), false));
        }
        if requests & 2 != 0 {
            member(&mut self.counted, index, false);
        }
        if requests & 4 != 0 {
            changes.publish(Some(row.part),(row.scope, row.owner.clone(), row.record.pose, PoseUse::Break, false));
        }
    }

        let mut state = k::RcRowState::default();
        let raw = k::RcDraw {
            sort: draw.sort,
            flags: u32::from(draw.payload.is_some())
                | (u32::from(draw.poses.is_some()) << 1)
                | (u32::from(draw.count.is_some()) << 2)
                | (u32::from(draw.clip_id.is_some()) << 3)
                | (u32::from(draw.ordered_by_pose) << 4)
                | (u32::from(draw.told_pose) << 5),
            payload: draw.payload.map_or(0, |p| p.index),
            poses: draw.poses.map_or(0, |p| p.first),
            words0: draw.words[0],
            words1: draw.words[1],
            clip: draw.clip,
            clip_id: draw.clip_id.map_or(0, |id| id.slot.into()),
            count: draw.count.unwrap_or_default(),
        };
        let r = k::rc_store_set(&mut state, &raw, pose, self.serial, ordered).unwrap();
        let record = Record {
            pose: r.pose,
            payload: draw.payload.filter(|p| r.flags & 1 != 0 && p.index == r.payload),
            words: [r.words0, r.words1],
            poses: draw.poses.filter(|p| r.flags & 2 != 0 && p.first == r.poses),
            sort: r.sort,
            clip: r.clip,
            count: (r.flags & 4 != 0).then_some(r.count),
        };

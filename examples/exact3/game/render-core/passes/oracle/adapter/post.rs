        use crate::PassTarget;
        let mut bytes = Vec::new();
        let mut ends = Vec::new();
        let mut rows: Vec<_> = seat.schedule.iter().chain(&schedule).map(|p| {
            let (tag, name, [width, height]) = match p.target {
                PassTarget::View => (0, "", [0, 0]),
                PassTarget::Depth(name, size) => (1, name, size),
                PassTarget::Color(name, size) => (2, name, size),
                PassTarget::Linear(name, size) => (3, name, size),
            };
            bytes.extend_from_slice(name.as_bytes());
            ends.push(bytes.len().try_into().unwrap());
            k::RcPassTarget {tag, name:0, width, height}
        }).collect();
        assert!(k::rc_post_intern(&mut rows,&ends,&bytes).unwrap());
        let (old, fresh) = rows.split_at(seat.schedule.len());
        let flags: Vec<_> = seat.schedule.iter().map(|p|p.color_only as u8).collect();
        let bits = k::rc_post_schedule(hooks, old, fresh, old.len().try_into().unwrap(), fresh.len().try_into().unwrap(), &flags).unwrap();
        let retire = k::rc_post_finish(bits).unwrap();

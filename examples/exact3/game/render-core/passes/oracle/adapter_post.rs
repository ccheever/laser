        use crate::PassTarget;
        let mut names = Vec::new();
        let mut target = |p: &ScheduledPass| {
            let (tag, name, [width, height]) = match p.target {
                PassTarget::View => return k::RcPassTarget::default(),
                PassTarget::Depth(name, size) => (1, name, size),
                PassTarget::Color(name, size) => (2, name, size),
                PassTarget::Linear(name, size) => (3, name, size),
            };
            let id = names.iter().position(|&s| s == name).unwrap_or_else(|| {
                names.push(name);
                names.len() - 1
            });
            k::RcPassTarget {tag, name:(id+1).try_into().unwrap(), width, height}
        };
        let old: Vec<_> = seat.schedule.iter().map(&mut target).collect();
        let fresh: Vec<_> = schedule.iter().map(target).collect();
        let flags: Vec<_> = seat.schedule.iter().map(|p|p.color_only as u8).collect();
        let lit = renderer.post.unwrap().1.filter.is_some();
        let hooks = k::RcPassHooks { post:1 + lit as u32 + 2 * MULTI as u32, layers:0 };
        let bits = k::rc_post_schedule(hooks, &old, &fresh, old.len().try_into().unwrap(), fresh.len().try_into().unwrap(), &flags).unwrap();
        assert_ne!(bits,u32::MAX);
        let retire = k::rc_post_retire(bits&1!=0,bits&2!=0,bits&4!=0,bits&8!=0,bits&16!=0,bits&32!=0).unwrap();

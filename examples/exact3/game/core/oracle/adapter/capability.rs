        // as_any belongs to the registered game. Request each comparison
        // separately so an unvisited capability never receives a call.
        let count = self.capabilities.len().try_into().unwrap();
        let mut search = if write {
            crate::gc::gc_world_capability_mut(count).unwrap()
        } else {
            crate::gc::gc_world_capability(count).unwrap()
        };
        while search.action == 1 {
            let at = search.slot;
            let matches = self.capabilities[at as usize].as_any().is::<T>();
            assert!(crate::gc::gc_world_capability_result(&mut search, at, matches).unwrap());
        }
        if search.action == 0 {
            let name = type_name::<T>();
            let mut dst = vec![0; name.len() + 70];
            let n = crate::gc::gc_world_capability_missing(name.as_bytes(), &mut dst).unwrap();
            assert_eq!(n as usize, dst.len());
            let reason = String::from_utf8(dst).unwrap();
            panic!("{reason}")
        }
        assert_eq!(search.action, if write { 3 } else { 2 });
        search.slot as usize

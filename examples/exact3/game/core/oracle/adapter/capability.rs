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
            panic!(
                "the capability `{}` is not registered; add it to the game's registration",
                type_name::<T>()
            )
        }
        assert_eq!(search.action, if write { 3 } else { 2 });
        search.slot as usize

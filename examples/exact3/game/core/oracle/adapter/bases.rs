        let mut lists = crate::list_owner::host::Session::new(1).unwrap();
        lists.create(0).unwrap();
        for (list, base) in &schema.resource_bases {
            assert!(lists.register(0, list.0, *base).unwrap());
        }
        let bases = RefCell::new(lists);

        let mut guards = crate::guard_owner::host::Session::new(1).unwrap();
        guards.create(0).unwrap();
        for slot in &slots {
            assert!(guards.register(0, slot.content).unwrap());
        }
        let guards = RefCell::new(guards);

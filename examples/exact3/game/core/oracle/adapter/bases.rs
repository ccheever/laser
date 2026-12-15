        let mut lists = crate::list_owner::host::Session::new(1).unwrap();
        lists.create(0).unwrap();
        for (list, base) in &schema.resource_bases {
            assert!(lists.register(0, list.0, *base).unwrap());
        }
        let bases = RefCell::new(lists);

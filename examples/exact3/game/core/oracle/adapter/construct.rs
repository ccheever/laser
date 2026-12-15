        crate::pose::bind_fallback(&mut store);
        let scratch = Default::default();
        let resources = Resources::new(&schema);
        let registered = &schema.registration.capabilities;
        let ids: Vec<_> = registered.iter()
            .map(|(list, _, _)| list.map_or(0, |id| id.0)).collect();
        let present: Vec<_> = registered.iter()
            .map(|(list, _, _)| u8::from(list.is_some())).collect();
        let pose = crate::pose::list().id.0;
        let mut plan = crate::gc::gc_world_construct(&ids, &present, pose, seed).unwrap();
        let mut capabilities = Vec::with_capacity(registered.len());
        while plan.action == 1 {
            let at = plan.slot;
            let make = registered[at as usize].1;
            let list = plan.listed.then_some(exact_game_store::ListId(plan.list));
            let made = std::panic::catch_unwind(|| make(EngineKey::of(list)));
            assert!(crate::gc::gc_world_constructed(
                &mut plan, &ids, &present, pose, at, made.is_ok(),
            ).unwrap());
            match made {
                Ok(value) => capabilities.push(value),
                Err(panic) => {
                    assert_eq!(plan.action, 3);
                    std::panic::resume_unwind(panic)
                }
            }
        }
        assert_eq!(plan.action, 2);
        World {
            scratch,
            resources,
            capabilities,
            key: EngineKey::of(plan.listed.then_some(exact_game_store::ListId(plan.list))),
            store,
            schema,
            tick: plan.tick,
            seed: plan.seed,

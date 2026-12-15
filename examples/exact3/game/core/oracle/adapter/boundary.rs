        // A hook receives a borrowed World and an exclusive capability.
        // The unwind guard restores the host boxes even if the hook panics.
        struct Taken<'w> {
            world: &'w mut World,
            capabilities: Vec<Box<dyn Capability>>,
            session: crate::gc::GcBoundary,
        }
        impl Drop for Taken<'_> {
            fn drop(&mut self) {
                if self.session.waiting {
                    // Preserve the original panic payload across cleanup.
                    let _ = crate::gc::gc_world_hook_result(&mut self.session, 2);
                }
                self.world.capabilities = std::mem::take(&mut self.capabilities);
            }
        }
        let schema = w.schema.clone();
        let hooks = schema.boundary_hooks.get_or_init(|| {
            schema.registration.capabilities.iter()
                .map(|(_, _, hook)| u8::from(hook.is_some())).collect()
        });
        let session = crate::gc::gc_world_boundary(w.tick, w.store.frozen()).unwrap();
        let capabilities = std::mem::take(&mut w.capabilities);
        let taken = &mut Taken { world: w, capabilities, session };
        let world = &*taken.world;
        let _read_only = (taken.session.frozen && !taken.session.previous)
            .then(|| world.store.read_only());
        loop {
            let at = crate::gc::gc_world_next_hook(&mut taken.session, hooks).unwrap();
            if !taken.session.taken {
                break;
            }
            let at = at as usize;
            let hook = schema.registration.capabilities[at].2.unwrap();
            hook(&mut *taken.capabilities[at], world);
            assert!(crate::gc::gc_world_hook_result(&mut taken.session, 0).unwrap());
        }

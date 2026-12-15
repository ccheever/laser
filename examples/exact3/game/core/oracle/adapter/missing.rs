    #[track_caller]
    fn missing_component<C: Stored>(&self, entity: Entity) -> ! {
        let name = std::any::type_name::<C>();
        let mut bytes = vec![0; name.len() + 64];
        let n = crate::gc::gc_world_missing(
            entity.index, entity.generation, self.store.alive(entity),
            name.as_bytes(), &mut bytes,
        ).unwrap();
        assert_ne!(n, 0);
        let reason = std::str::from_utf8(&bytes[..n as usize]).unwrap();
        panic!("{reason}")
    }

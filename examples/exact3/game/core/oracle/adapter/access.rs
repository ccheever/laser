    fn read<R: Resource>(&self, required: bool) -> Option<Res<'_, R>> {
        let slot = self.slot::<R>();
        let value = slot.value.try_borrow();
        let access = crate::gc::gc_resource_open(
            slot.holds.get(), false, false, slot.content, value.is_ok(),
            value.as_ref().is_ok_and(|v| v.is_some()),
        ).unwrap();
        match access.status {
            0 => (),
            1 if !required => return None,
            1 => unset::<R>(),
            2 => panic!(
                "the resource `{}` is being written, so it cannot be read",
                type_name::<R>()
            ),
            _ => panic!("too many active readers"),
        }
        let value = CellRef::map(value.unwrap(), |value| {
            value.as_ref().unwrap().as_any().downcast_ref()
                .expect("a slot holds its list's resource")
        });
        slot.holds.set(access.holds);
        Some(Res(value, Access(&slot.holds, false)))
    }

    #[track_caller]
    pub fn get<R: Resource>(&self) -> Res<'_, R> {
        self.read(true).unwrap()
    }

    #[track_caller]
    pub fn try_get<R: Resource>(&self) -> Option<Res<'_, R>> {
        self.read(false)
    }

    #[track_caller]
    pub fn get_mut<'w, R: Resource>(&'w self, store: &'w Store) -> ResMut<'w, R> {
        // Check the world restriction even for unregistered resources.
        let preflight = crate::gc::gc_resource_open(0, true, store.frozen(), false, true, true).unwrap();
        assert!(preflight.status != 3, "the resource `{}` cannot be written here: the world is read-only in `present` and `view`; change saved state in `tick`", type_name::<R>());
        let slot = self.slot::<R>();
        let value = slot.value.try_borrow_mut();
        let access = crate::gc::gc_resource_open(
            slot.holds.get(), true, false, slot.content, value.is_ok(),
            value.as_ref().is_ok_and(|v| v.is_some()),
        ).unwrap();
        match access.status {
            0 => (),
            1 => unset::<R>(),
            2 => panic!(
                "the resource `{}` is borrowed, so it cannot be written",
                type_name::<R>()
            ),
            4 => panic!("the content resource `{}` is immutable; change the content the game is built with, not the running world", slot.name),
            _ => unreachable!(),
        }
        let value = value.unwrap();
        slot.holds.set(access.holds);
        ResMut {
            value,
            _access: Access(&slot.holds, true),
            slot,
            store,
            written: false,
            #[cfg(debug_assertions)]
            at: std::panic::Location::caller(),
            _resource: std::marker::PhantomData,
        }
    }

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
            1 | 2 => resource_refused(access.status, false, type_name::<R>()),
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
        if preflight.status == 3 {
            resource_refused(preflight.status, true, type_name::<R>());
        }
        let slot = self.slot::<R>();
        let value = slot.value.try_borrow_mut();
        let access = crate::gc::gc_resource_open(
            slot.holds.get(), true, false, slot.content, value.is_ok(),
            value.as_ref().is_ok_and(|v| v.is_some()),
        ).unwrap();
        match access.status {
            0 => (),
            1 | 2 => resource_refused(access.status, true, type_name::<R>()),
            4 => resource_refused(access.status, true, slot.name),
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

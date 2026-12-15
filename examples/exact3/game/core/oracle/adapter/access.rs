    fn read<R: Resource>(&self, required: bool) -> Option<Res<'_, R>> {
        let index = self.slot_index::<R>();
        let slot = &self.slots[index];
        let value = slot.value.try_borrow();
        let status = self.guards.borrow_mut().open(
            0, index as u32, false, false, value.is_ok(), slot.stamp.get().tag != 0,
        ).unwrap();
        match status {
            0 => (),
            1 if !required => return None,
            1 | 2 => resource_refused(status, false, type_name::<R>()),
            _ => panic!("too many active readers"),
        }
        let guard = Access(&self.guards, index as u32, false);
        let value = CellRef::map(value.unwrap(), |value| {
            value.as_ref().unwrap().as_any().downcast_ref()
                .expect("a slot holds its list's resource")
        });
        Some(Res(value, guard))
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
        let index = self.slot_index::<R>();
        let slot = &self.slots[index];
        let value = slot.value.try_borrow_mut();
        let status = self.guards.borrow_mut().open(
            0, index as u32, true, false, value.is_ok(), slot.stamp.get().tag != 0,
        ).unwrap();
        match status {
            0 => (),
            1 | 2 => resource_refused(status, true, type_name::<R>()),
            4 => resource_refused(status, true, slot.name),
            _ => unreachable!(),
        }
        let guard = Access(&self.guards, index as u32, true);
        let value = value.unwrap();
        ResMut {
            value,
            _access: guard,
            slot,
            store,
            written: false,
            #[cfg(debug_assertions)]
            at: std::panic::Location::caller(),
            _resource: std::marker::PhantomData,
        }
    }

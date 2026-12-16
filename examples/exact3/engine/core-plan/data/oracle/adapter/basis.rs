        let owned: Vec<_> = self.plan.slots.iter().map(|s| u8::from(s.owner.is_some())).collect();
        let derives = self.plan.derives.len();
        let resources = self.plan.resources.len();
        let mut order = vec![0; owned.len() + derives + resources];
        let n = ffi::cp_session_data_basis(&owned, derives.try_into().unwrap(),
            resources.try_into().unwrap(), DATA, state.data.is_some(), &mut order).unwrap();
        assert_ne!(n, u32::MAX);
        order[..n as usize].iter().filter_map(|&row| {
            let index = row as u32;
            match row >> 32 {
                0 => self.slot(SlotsId(index)),
                1 => self.derive(exact_plan::DerivesId(index)),
                2 => self.resource_value(index as usize),
                _ => unreachable!(),
            }
        }).cloned().collect()

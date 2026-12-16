        let value = if CARRY {
            let mut cursor = [0u64; 2];
            let mut reply = false;
            let mut query = "";
            let mut name = "";
            let rows = carry.as_ref().map_or(0, |seed| seed.carry.root_slots.len());
            loop {
                let request = port::native::ffi::cp_session_carry_slot(
                    CARRY, carry.is_some(), rows as u64, query.as_bytes(), name.as_bytes(),
                    reply, &mut cursor,
                ).unwrap();
                let index = cursor[1] as usize;
                match request {
                    1 => {
                        let mutations: Vec<_> = p.mutations.iter().map(|m| m.slot.0).collect();
                        let slot = |v: Option<SlotsId>| v.map_or(u32::MAX, |id| id.0);
                        reply = port::native::ffi::cp_session_data_snapshot(
                            i as u32, p.slots.len() as u32, row.owner.is_some(), row.late,
                            slot(p.router), slot(p.locale), slot(p.format), &mutations,
                        ).unwrap();
                    }
                    2 => {
                        carry.as_deref_mut().unwrap().boot_inits.push(None);
                        break init_value;
                    }
                    3 => {
                        carry.as_deref_mut().unwrap().boot_inits.push(Some(init_value.clone()));
                        query = p.str(row.name);
                    }
                    4 => name = &carry.as_ref().unwrap().carry.root_slots[index].0,
                    5 => {
                        let old = &carry.as_ref().unwrap().carry;
                        reply = carried_types::types_compatible(
                            &old.old_plan, old.root_slots[index].1, p, row.ty,
                        );
                    }
                    6 => {
                        let live = &carry.as_ref().unwrap().carry.root_slots[index].2;
                        reply = checker.check(p, 2, row.ty, live) == 0;
                    }
                    7 => {
                        let seed = carry.as_deref_mut().unwrap();
                        seed.report.carried_slots.push(query.to_owned());
                        break seed.carry.root_slots[index].2.clone();
                    }
                    8 => {
                        carry.as_deref_mut().unwrap().report.reset_slots.push(query.to_owned());
                        break init_value;
                    }
                    9 => break init_value,
                    code => panic!("invalid carry request {code}"),
                }
            }
        } else {
            init_value
        };

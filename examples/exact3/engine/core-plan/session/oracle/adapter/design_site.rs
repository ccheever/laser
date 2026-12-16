                let repeated = self.occurrence(slot);
                let key = |id: u32| u64::from(id) + 1;
                let result = port::native::ffi::cp_session_design_site(
                    repeated.map_or(0, |(id, _)| key(*id)),
                    self.mounted.node(slot).map_or(0, |id| key(id.0)),
                    self.core.declaration(slot).map_or(0, key),
                ).unwrap();
                assert_ne!(result, u64::MAX);
                if result != 0 {
                    let ctx = (result & (1 << 33) != 0).then(|| repeated.unwrap().1.clone());
                    let id = exact_plan::NodesId((result - 1) as u32);
                    mounted_slots.push((slot, id, ctx));
                }

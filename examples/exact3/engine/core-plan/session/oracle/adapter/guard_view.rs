                {
                    let mut msg = [0; 2];
                    let mut reply = 0;
                    let mut router_value = None;
                    let view = loop {
                        let request = port::native::ffi::cp_session_guard_view(
                            router_slot_idx.map_or(1 << 32, |i| i as u64),
                            hold_slot_idx.map_or(1 << 32, |i| i as u64),
                            reply, &mut msg,
                        ).unwrap();
                        let index = msg[1] as usize;
                        let loan = match request {
                            1 => candidate.changes.get(&index),
                            2 => state.graph.slots.get(index).map(|s| &s.value),
                            3 => break None,
                            4 | 5 => break Some((router_value.unwrap(), request == 5)),
                            code => panic!("guard view {code}"),
                        };
                        reply = match loan {
                            None => 1,
                            Some(Value::Bool(true)) => 3,
                            Some(_) => 2,
                        };
                        if msg[0] < 3 { router_value = loan.cloned(); }
                    };
                    if let Some((router_val, was_holding)) = view {
                        let router_slot = self.plan.router.unwrap();

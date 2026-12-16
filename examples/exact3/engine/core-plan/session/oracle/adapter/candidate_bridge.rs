            let mut cursor = [0; 3];
            for (id, value) in final_writes {
                let request = port::native::ffi::cp_session_stage_request(
                    id.0.into(), self.plan.slot(id).owner.is_some(), &mut cursor,
                ).unwrap();
                let result = match request {
                    1 => candidate.stage(
                        &state.graph, turn, id.0 as usize, value, &mut affected,
                        exact_core_eval::equivalent,
                    ),
                    2 => context.stage(&mut locals, id.0, value, exact_core_eval::equivalent),
                    code => panic!("candidate write request {code}"),
                };
                match port::native::ffi::cp_session_stage_reply(
                    request, result.is_ok(), &mut cursor,
                ).unwrap() {
                    0 => (),
                    3 => return Err(result.unwrap_err()),
                    code => panic!("candidate write reply {code}"),
                }
            }

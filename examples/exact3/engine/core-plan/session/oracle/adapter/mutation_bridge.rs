            let mutation_changes = {
                let mut input = Some((sends, mutation_reply));
                let mut changes = None;
                let mut error = None;
                let mut answer = 0;
                let mut msg = [0; 4];
                let submitted = writes.len() as u64;
                loop {
                    match port::native::ffi::cp_session_mutation_step(
                        DATA, state.data.is_some(), submitted, answer, &mut msg,
                    ).unwrap() {
                        0 => (),
                        6 => return Err(CoreFault::ResourceExhausted),
                        code => panic!("write check status {code}"),
                    }
                    answer = 0;
                    match msg[0] {
                        1 => {
                            let (sends, reply) = input.take().unwrap();
                            let data = state.data.as_ref().unwrap();
                            match data.mutations(&self.plan, sends, &writes, head, reply) {
                                Ok(None) => (),
                                Ok(Some(effects)) => {
                                    answer = 1 + u32::from(effects.value.is_some());
                                    changes = Some(effects);
                                }
                                Err(fault) => { error = Some(fault); answer = 3; }
                            }
                        }
                        2 => writes.push(changes.as_ref().unwrap().value.as_ref().unwrap().clone()),
                        3 => port::mutation_refresh(&mut demands, &changes.as_ref().unwrap().refresh)?,
                        4 => {
                            let (id, value) = &writes[msg[2] as usize];
                            let row = self.plan.slot(*id);
                            answer = checker.check(&self.plan, 1, row.ty, value);
                        }
                        5 => break changes,
                        6 => return Err(error.unwrap()),
                        7 => {
                            let row = self.plan.slot(writes[msg[2] as usize].0);
                            let name = self.plan.str(row.name);
                            return Err(refuse(port::boundary(msg[3] as u32, None, name, None), CoreFault::TypeMismatch));
                        }
                        code => panic!("write check request {code}"),
                    }
                }
            };
            let mut locals = LocalWrites::new();

            let mut cursor = [0; 3];
            let mut font_error = None;
            let mut failed = false;
            loop {
                let request = port::native::ffi::cp_session_precommit(
                    SELECT, font.is_some(), state.routes.is_some(), commands.len() as u64,
                    failed, &mut cursor,
                ).unwrap();
                match request {
                    1 => match font.as_deref().unwrap().stage(turn, &mut commands, &mut journal) {
                        Ok(size) => next_size = size,
                        Err(error) => {
                            failed = true;
                            font_error = Some(error);
                        }
                    },
                    2 => {
                        let (name, args) = &mut commands[cursor[1] as usize];
                        failed = port::window_url(&self.plan, state.routes.as_ref(), name, args).is_err();
                    }
                    3 => break,
                    4 => return Err(font_error.unwrap()),
                    5 => return Err(refuse(ActionError::RouterRefused, CoreFault::InvalidPlan)),
                    code => panic!("precommit request {code}"),
                }
            }

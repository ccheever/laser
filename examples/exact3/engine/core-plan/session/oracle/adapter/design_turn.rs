        let next = match &next_styles {
            None => 0,
            Some(None) => 1,
            Some(Some(_)) => 2,
        };
        let baked = match port::native::ffi::cp_session_design_table(
            self.styles.is_some(), next,
        ).unwrap() {
            0 => None,
            1 => self.styles.as_ref(),
            2 => next_styles.as_ref().unwrap().as_ref(),
            code => panic!("unknown style table {code}"),
        }.and_then(|s| s.values());
        let columns = links.selected_columns::<SELECT>();
        let mounted = &mut self.mounted;
        let result = self.core.turn(|turn| {
            turn.with_baked_styles(baked, |turn| {
                let mut edits = updates.into_iter();
                let mut fields = dynamic.into_iter();
                let mut fault = None;
                loop {
                    let request = port::native::ffi::cp_session_design_step(
                        edits.len() as u64, fields.len() as u64, fault.is_some(),
                    ).unwrap();
                    let reply = match request {
                        1 => {
                            let (slot, prop, val) = edits.next().unwrap();
                            turn.set_style_value(slot, prop, val)
                        }
                        2 => {
                            let (slot, field, val) = fields.next().unwrap();
                            crate::field::publish::<SELECT>(
                                columns, field, turn, &mut mounted.names, slot, val.as_ref(), None,
                            )
                        }
                        3 => return Ok(()),
                        4 => return Err(fault.unwrap()),
                        code => panic!("unknown style request {code}"),
                    };
                    fault = reply.err();
                }
            })
        });
        let mask = port::native::ffi::cp_session_design_publish(
            result.is_ok(), next, stateful,
        ).unwrap();
        if mask == 0 {
            return Err(format!("replace_design_plan refused: {:?}", result.unwrap_err()));
        }
        assert_eq!(mask & 1, 1);
        self.plan = plan;
        if mask & 2 != 0 {
            self.styles = next_styles.unwrap();
        }
        if mask & 4 != 0 {
            self.state.as_mut().unwrap().theme = links.theme;
        }
        Ok(())

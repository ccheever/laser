"""Lend one live core Turn to the pre-settlement callback requested by K."""


def install_before(path, replace):
    replace(path, "            before_settlement(turn, state)?;", "            let staged_router =", """
            // The cursor is local to this invocation. Its only pair of
            // provider handles denotes this closure's turn and state.
            let mut cursor = [0; 4];
            let step = |at, failed: bool, cursor: &mut [u64;4]| {
                port::native::ffi::cp_before_step(
                    1, 1, commands.len() as u64, at, u32::from(failed), cursor,
                ).unwrap()
            };
            assert_eq!(step(0, false, &mut cursor), 1);
            #[cfg(test)]
            let skip = std::env::var("CP_BEFORE_FAULT").as_deref() == Ok("skip");
            #[cfg(not(test))]
            let skip = false;
            let response = if skip { Ok(()) } else { before_settlement(turn, state) };
            let mut phase = step(0, response.is_err(), &mut cursor);
            #[cfg(test)]
            if std::env::var("CP_BEFORE_FAULT").as_deref() == Ok("reply") && phase == 4 {
                phase = 3;
            }
            if phase == 4 {
                return Err(response.unwrap_err());
            }
            while phase == 2 {
                let at = cursor[2];
                let (name, args) = &commands[at as usize];
                let valid = state.session_port.as_ref().unwrap().dialog(name, args.len(), || {
                    args.first().and_then(Value::as_str).is_some_and(|id| {
                        turn.has_dialog_target(id, crate::vocab::PropId::Popover as u16)
                    })
                });
                phase = step(at, !valid, &mut cursor);
                if phase == 4 {
                    return Err(CoreFault::InvalidPlan);
                }
            }
            assert_eq!(phase, 3);
""")

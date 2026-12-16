impl<const DATA: bool, const SELECT: u32> Session<DATA, SELECT> {
    fn deliver(
        &mut self, mode: u32, target: SlotId, kind: EventKind,
        mut payload: Option<Value>, mut extra: impl ExactSizeIterator<Item=Value>, now: Option<f64>,
    ) -> Result<Vec<SlotsId>, ActionError> {
        let missing = ActionError::Event(EventError::UnknownTarget(target));
        self.sampled(now, missing, |s| {
            let offered = extra.len() as u64;
            let mut cursor = [0; 2];
            let mut reply = 0;
            let mut resolved = None;
            let mut changed = None;
            let mut error = None;
            let (mut bound, mut declared) = (0, 0);
            loop {
                let request = port::native::ffi::cp_session_event_step(
                    mode, kind as u32, bound, declared, offered, reply, &mut cursor,
                ).unwrap();
                match request {
                    1 | 2 => {
                        let value = if request == 2 { payload.take() } else { None };
                        match s.invocation(target, kind, value) {
                            Ok((action, args, context)) => {
                                bound = args.len() as u64;
                                if request == 1 { declared = s.plan.action(action).params.len.into(); }
                                resolved = Some((action, args, context));
                            }
                            Err(e) => error = Some(e),
                        }
                    }
                    3 => {
                        let (action, mut args, context) = resolved.take().unwrap();
                        let count = cursor[1] as usize;
                        if mode < 3 && std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                            std::eprintln!("K payload {mode} kind {} count {count}", kind as u64);
                        }
                        args.extend(extra.by_ref().take(count));
                        match s.invoke(action, &args, context, |_, _| Ok(())) {
                            Ok(ids) => changed = Some(ids),
                            Err(e) => error = Some(e),
                        }
                    }
                    4 => return Ok(changed.take().unwrap()),
                    5 => return Err(error.take().unwrap()),
                    6 => match error.take().unwrap() {
                        ActionError::Event(EventError::Argument(trap)) => return Err(ActionError::Trap(trap)),
                        _ => unreachable!(),
                    }
                    code => panic!("event request {code}"),
                }
                reply = match &error {
                    None => 1,
                    Some(ActionError::Event(EventError::Argument(_))) => 2,
                    Some(_) => 3,
                };
            }
        })
    }
}

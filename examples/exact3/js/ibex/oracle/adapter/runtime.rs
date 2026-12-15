fn signatures_from_plan() {
    let mut out = crate::ibx_names::Names::default();
    let mut shapes = PlanShapes::new(plan);
    let mut cursor = [0; 2];
    let mut done = 0;
    let mut params = 0;
    let mut include = false;
    let mut args = Vec::new();
    let mut result = None;
    let mut error = None;
    loop {
        done = crate::k::ibx_row(
            &mut cursor,
            plan.sources.len() as u64,
            params,
            done,
            include,
            error.is_none(),
        )
        .unwrap();
        if done == 5 {
            return Ok(out.into_entries().collect());
        }
        let source = &plan.sources[cursor[0] as usize];
        let name = plan.str(source.name);
        match done {
            1 => {
                params = source.params.len as u64;
                include = crate::k::ibx_signature(name.as_bytes()).unwrap();
            }
            2 => {
                let index = crate::k::ibx_param(
                    source.params.start,
                    source.params.len,
                    cursor[1],
                    plan.source_params.len() as u64,
                )
                .unwrap();
                let ty = plan.source_params[index as usize].ty;
                match shapes.shape(ty) {
                    Ok(shape) => args.push(shape),
                    Err(e) => error = Some(e),
                }
            }
            3 => match shapes.shape(source.ty) {
                Ok(shape) => result = Some(shape),
                Err(e) => error = Some(e),
            },
            4 => {
                out.insert(
                    name.to_string(),
                    CallSignature {
                        args: std::mem::take(&mut args),
                        result: result.take(),
                    },
                )
                .map_err(|detail| RuntimeFault::RuntimeError { detail })?;
            }
            6 | 7 => {
                return Err(RuntimeFault::RuntimeError {
                    detail: crate::turn_host::ibx_diagnostic(done, name, &error.unwrap()),
                });
            }
            _ => unreachable!(),
        }
    }
}
fn call() {
    let call = Call {
        capability: (),
        target: source.into(),
        source: source.into(),
        args: PlanValue::list(args.to_vec()).to_bytes(),
    };
    let reply = self.dispatcher.answer(&call);
    let (kind, decoded) = match &reply {
        Reply::Called(Ok(bytes)) => (1, Some(PlanValue::from_bytes(bytes))),
        Reply::Called(Err(_)) => (2, None),
        _ => (3, None),
    };
    let detail =
        match crate::k::ibx_answer(kind, decoded.as_ref().is_some_and(Result::is_ok)).unwrap() {
            1 => return Ok(decoded.unwrap().unwrap()),
            2 => format!(
                "decode answer for `{source}`: {:?}",
                decoded.unwrap().unwrap_err()
            ),
            3 => {
                let Reply::Called(Err(failure)) = reply else {
                    unreachable!()
                };
                failure.message
            }
            4 => format!("unexpected reply for `{source}`: {reply:?}"),
            _ => unreachable!(),
        };
    Err(RuntimeFault::RuntimeError { detail })
}

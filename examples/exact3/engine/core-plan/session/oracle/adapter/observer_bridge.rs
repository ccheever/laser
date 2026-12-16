impl<S: Scope> FailureObserver<'_, S> {
    fn nested_read(
        &mut self, plan: &Plan, pc: usize, mode: u32, pick: u64,
        body: Option<exact_plan::Code>, unsettled: bool,
        inner: impl FnOnce(&mut S) -> Result<Option<Value>, Trap>,
    ) -> Result<Option<Value>, Trap> {
        let saved = self.use_chain;
        let mut cursor = [0, self.depth as u64, self.remaining as u64, saved.len() as u64, 0, 0];
        let mut reply = 0;
        let mut steps = None;
        let mut evaluated = None;
        let mut inner_read = Some(inner);
        let mut cached = None;
        loop {
            let code = port::native::ffi::cp_session_observer_step(
                mode, pick, body.is_some(), unsettled, self.hit, reply, &mut cursor,
            ).unwrap();
            if cursor[5] != 0 && std::env::var_os("CP_TRACE_NUMBERS").is_some() {
                std::eprintln!("K enter {},{},{} {}", self.depth, self.remaining, body.is_some() as u8, cursor[5]);
            }
            self.depth = cursor[1] as u8;
            self.remaining = cursor[2] as u32;
            self.use_chain = &saved[..cursor[3] as usize];
            reply = 2;
            match code {
                1 => {
                    steps = exact_core_eval::lower(plan.code(body.unwrap())).ok();
                    if steps.is_none() { reply = 1; }
                }
                2 => {
                    let result = exact_core_eval::run(&steps.take().unwrap(), plan, self);
                    cursor[2] = self.remaining as u64;
                    if result.is_err() { reply = 1; }
                    evaluated = Some(result.map(Some));
                }
                3 | 4 => {
                    let result = inner_read.take().unwrap()(self.inner);
                    if result.is_err() { reply = 1; }
                    cached = Some(result);
                }
                7 => return evaluated.unwrap(),
                8 => return cached.unwrap(),
                9 => return Err(Trap::CallDepth { pc }),
                10 => return Err(Trap::Malformed { pc }),
                11 => return Err(Trap::IterationLimit { pc }),
                _ => panic!("nested read {code}"),
            }
        }
    }
}

fn eval_reads_failure<const DATA: bool>(
    plan: &Plan,
    state: &State,
    changes: &BTreeMap<usize, Value>,
    ctx: Option<&Context<Value>>,
    use_chain: &[u32],
    code: exact_plan::Code,
    target: FailureTarget,
) -> Result<bool, String> {
    let mut cursor = [0, 0, 0, use_chain.len() as u64, 0, 0];
    let mut reply = 0;
    let mut steps = None;
    let mut hit = false;
    loop {
        let phase = port::native::ffi::cp_session_observer_step(
            0, 0, true, false, hit, reply, &mut cursor,
        ).unwrap();
        match phase {
            1 => {
                steps = exact_core_eval::lower(plan.code(code)).ok();
                reply = if steps.is_some() { 2 } else { 1 };
            }
            2 => {
                let mut image = Image::<DATA>::new(state, changes);
                if let Some(ctx) = ctx { image.context = ctx.clone(); }
                let mut obs = FailureObserver {
                    plan, inner: &mut image, use_chain, target, hit,
                    depth: cursor[1] as u8, remaining: cursor[2] as u32,
                };
                reply = match exact_core_eval::run(&steps.take().unwrap(), plan, &mut obs) {
                    Ok(_) => 2,
                    Err(Trap::CallDepth { .. } | Trap::IterationLimit { .. }) => 3,
                    Err(_) => 1,
                };
                hit = obs.hit;
            }
            12 => return Ok(false),
            13 => return Ok(true),
            14 => return Err("a failure view exceeds the verifier's derive-read bound".into()),
            _ => panic!("top level read {phase}"),
        }
    }
}

impl Default for EngineConfig {
    fn default() -> Self {
        let v = |i| k::ja_defaults(i).unwrap();
        Self {
            memory_limit_bytes: v(0) as usize,
            runaway_timeout_ms: v(1),
            max_stack_bytes: v(2) as usize,
            disable_eval: v(3) != 0,
            freeze_intrinsics: v(4) != 0,
            agent_seed: (v(5) != 0).then(|| v(6)),
        }
    }
}
impl RuntimeFault {
    fn parts(&self) -> (u32, u64, &str) {
        match self {
            Self::MemoryLimitExceeded { limit_bytes } => (1, *limit_bytes as u64, ""),
            Self::TurnTimeout { timeout_ms } => (2, *timeout_ms, ""),
            Self::ForbiddenGlobal { name } => (3, 0, name),
            Self::UnsettledMicrotask { detail } => (4, 0, detail),
            Self::RuntimeError { detail } => (5, 0, detail),
            Self::EngineRetired { prior_fault } => (6, 0, prior_fault),
            Self::InvalidBytecode { detail } => (7, 0, detail),
            Self::UnknownExport { name } => (8, 0, name),
            Self::BadArguments { detail } => (9, 0, detail),
        }
    }
    fn render(&self, op: u32, source: &str) -> String {
        let (tag, num, text) = self.parts();
        let mut bytes = vec![0; source.len() + text.len() + 128];
        let n = k::ja_render(op, tag, num, source.as_bytes(), text.as_bytes(), &mut bytes).unwrap();
        assert_ne!(n, u32::MAX);
        bytes.truncate(n as usize);
        String::from_utf8(bytes).unwrap()
    }
    pub fn retires_vm(&self) -> bool {
        k::ja_retires(self.parts().0).unwrap()
    }
    pub fn prefix(&self) -> &'static str {
        static STRINGS: [std::sync::OnceLock<String>; 9] =
            [const { std::sync::OnceLock::new() }; 9];
        STRINGS[self.parts().0 as usize - 1].get_or_init(|| self.render(0, ""))
    }
    pub fn to_call_failure(&self, source: &str) -> CallFailure {
        let kind = [
            CallFailureKind::UnknownSource,
            CallFailureKind::BadArguments,
            CallFailureKind::Unavailable,
        ][k::ja_kind(self.parts().0).unwrap() as usize];
        CallFailure {
            kind,
            message: self.render(2, source),
        }
    }
}
impl fmt::Display for RuntimeFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render(1, ""))
    }
}
fn bad() -> RuntimeFault {
    RuntimeFault::BadArguments {
        detail: RuntimeFault::BadArguments {
            detail: String::new(),
        }
        .render(3, ""),
    }
}
pub fn decode_arg_list(data: &[u8]) -> Result<Vec<Value>, RuntimeFault> {
    let mut nodes = vec![0; 2 * data.len()];
    let n = k::ja_plan_decode(data, &mut nodes).unwrap() as usize;
    if n == 0 {
        return Err(bad());
    }
    // Project the K node tape into exact_plan's public Rust variants.
    let mut stack = Vec::new();
    for row in nodes[2..2 * n].rchunks_exact(2) {
        let x = row[1];
        let mut children = || stack.drain(stack.len() - x as usize..).rev().collect();
        let value = match row[0] {
            0 => Value::Number(f64::from_bits(x)),
            1 => Value::Bool(x != 0),
            2 => Value::str(
                std::str::from_utf8(&data[x as u32 as usize..][..(x >> 32) as usize]).unwrap(),
            ),
            3 => Value::Unit,
            4 => Value::Option(None),
            5 => Value::some(stack.pop().unwrap()),
            6 => Value::list(children()),
            7 => Value::record(children()),
            _ => unreachable!(),
        };
        stack.push(value);
    }
    stack.reverse();
    Ok(stack)
}
fn read_config(s: &mut k::host::Session) -> EngineConfig {
    let mut words = [0; 7];
    assert!(s.config(0, &mut words).unwrap());
    EngineConfig {
        memory_limit_bytes: words[0] as usize,
        runaway_timeout_ms: words[1],
        max_stack_bytes: words[2] as usize,
        disable_eval: words[3] != 0,
        freeze_intrinsics: words[4] != 0,
        agent_seed: (words[5] != 0).then_some(words[6]),
    }
}
pub struct StatelessDispatcher<E, F> {
    factory: F,
    engine: Option<E>,
    module_sizes: (usize, usize),
    signatures: Vec<CallSignature>,
    records: Vec<CallRecord>,
    session: std::cell::RefCell<k::host::Session>,
}
impl<E: JsEngine, F: FnMut(&EngineConfig) -> Result<E, RuntimeFault>> StatelessDispatcher<E, F> {
    pub fn new(
        config: EngineConfig,
        mut factory: F,
        module: CompiledModule,
        signatures: BTreeMap<String, CallSignature>,
    ) -> Result<Self, RuntimeFault> {
        let mut s = k::host::Session::new(1).unwrap();
        s.create(0).unwrap();
        let words = [
            config.memory_limit_bytes as u64,
            config.runaway_timeout_ms,
            config.max_stack_bytes as u64,
            config.disable_eval as u64,
            config.freeze_intrinsics as u64,
            config.agent_seed.is_some() as u64,
            config.agent_seed.unwrap_or_default(),
        ];
        assert!(s
            .configure(
                0,
                &words,
                module.name.as_bytes(),
                &module.bytes,
                module.format as u32
            )
            .unwrap());
        let engine = factory(&read_config(&mut s));
        assert_eq!(s.init(0, engine.is_ok()).unwrap(), engine.is_ok());
        let engine = Some(engine?);
        for (key, value) in &signatures {
            assert!(s
                .signature(
                    0,
                    key.as_bytes(),
                    value.args.len() as u32,
                    value.result.is_some()
                )
                .unwrap())
        }
        Ok(Self {
            factory,
            engine,
            module_sizes: (module.name.len(), module.bytes.len()),
            signatures: signatures.into_values().collect(),
            records: Vec::new(),
            session: s.into(),
        })
    }
    pub fn answer<C>(&mut self, call: &Call<C>) -> Reply {
        let s = self.session.get_mut();
        let mut fault = None;
        let mut outcome = None;
        let mut action = s.step(0, 0, &call.args, 0, false, 0, 0).unwrap();
        loop {
            let mut dead = false;
            match action {
                1 | 4 => dead = self.engine.as_ref().unwrap().is_retired(),
                2 => {
                    self.engine = None;
                    match (self.factory)(&read_config(s)) {
                        Ok(vm) => self.engine = Some(vm),
                        Err(e) => fault = Some(e),
                    }
                }
                3 => {
                    let index = s.find(0, call.source.as_bytes()).unwrap();
                    let mut name = vec![0; self.module_sizes.0];
                    let mut bytes = vec![0; self.module_sizes.1];
                    let format = [
                        BytecodeFormat::QuickJsNg,
                        BytecodeFormat::Hermes,
                        BytecodeFormat::Ibex,
                    ][s.module(0, &mut name, &mut bytes).unwrap() as usize];
                    let module = CompiledModule {
                        name: String::from_utf8(name).unwrap(),
                        bytes,
                        format,
                    };
                    match self.engine.as_mut().unwrap().call_stateless_bytes(
                        &module,
                        &call.source,
                        &call.args,
                        self.signatures.get(index as usize),
                    ) {
                        Ok(value) => outcome = Some(value),
                        Err(e) => fault = Some(e),
                    }
                }
                5 => break,
                6 => {
                    self.engine = None;
                    break;
                }
                _ => unreachable!(),
            }
            action = s
                .step(
                    0,
                    action,
                    &[],
                    fault.as_ref().map_or(0, |f| f.parts().0),
                    dead,
                    outcome.as_ref().map_or(0, |v| v.entropy_draws),
                    outcome.as_ref().map_or(0, |v| v.engine_crossings),
                )
                .unwrap();
        }
        let console_lines = outcome
            .as_mut()
            .map_or_else(Vec::new, |v| std::mem::take(&mut v.console_lines));
        let mut lines = Vec::new();
        for line in &console_lines {
            lines.extend_from_slice(&(line.len() as u32).to_le_bytes());
            lines.extend_from_slice(line.as_bytes())
        }
        if fault.is_none() && s.pending_fault(0).unwrap() == 9 {
            fault = Some(bad())
        }
        let (_, num, text) = fault.as_ref().map_or((0, 0, ""), RuntimeFault::parts);
        assert!(s
            .publish(0, call.source.as_bytes(), text.as_bytes(), &lines, num)
            .unwrap());
        let mut fields = [0; 4];
        assert!(s.read(0, self.records.len() as u32, &mut fields).unwrap());
        assert_eq!(fields[2], fault.as_ref().map_or(0, |f| f.parts().0 as u64));
        let reply = match &fault {
            Some(f) => Err(f.to_call_failure(&call.source)),
            None => Ok(outcome.unwrap().value_bytes),
        };
        self.records.push(CallRecord {
            source: call.source.clone(),
            entropy_draws: fields[0],
            console_lines,
            fault,
            vm_retired: fields[3] != 0,
            engine_crossings: fields[1] as u32,
        });
        Reply::Called(reply)
    }
    pub fn records(&self) -> &[CallRecord] {
        let n = self.session.borrow_mut().records(0).unwrap();
        &self.records[..n as usize]
    }
    pub fn replacements(&self) -> u64 {
        self.session.borrow_mut().replacements(0).unwrap()
    }
    pub fn live_vm_count(&self) -> usize {
        let n = self.engine.as_ref().map_or(0, JsEngine::live_vm_count);
        self.session.borrow_mut().live(0, n as u64).unwrap() as usize
    }
}

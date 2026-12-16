impl Default for EngineConfig {
    fn default() -> Self {
        let v = |i| k::ja_defaults(i).unwrap_or_default();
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
        let rendered = || -> Option<String> {
            let size = source.len().checked_add(text.len())?.checked_add(128)?;
            u32::try_from(size).ok()?;
            let mut bytes = Vec::new();
            bytes.try_reserve_exact(size).ok()?;
            bytes.resize(size, 0);
            let n =
                k::ja_render(op, tag, num, source.as_bytes(), text.as_bytes(), &mut bytes).ok()?;
            if n == u32::MAX || n as usize > size {
                return None;
            }
            bytes.truncate(n as usize);
            String::from_utf8(bytes).ok()
        };
        rendered().unwrap_or_else(|| "fault rendering failed in the K binding".into())
    }
    pub fn retires_vm(&self) -> bool {
        k::ja_retires(self.parts().0).unwrap_or(true)
    }
    pub fn prefix(&self) -> &'static str {
        static STRINGS: [std::sync::OnceLock<String>; 9] =
            [const { std::sync::OnceLock::new() }; 9];
        STRINGS[self.parts().0 as usize - 1].get_or_init(|| self.render(0, ""))
    }
    pub fn to_call_failure(&self, source: &str) -> CallFailure {
        let kind = match k::ja_kind(self.parts().0) {
            Ok(0) => CallFailureKind::UnknownSource,
            Ok(1) => CallFailureKind::BadArguments,
            _ => CallFailureKind::Unavailable,
        };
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
    let n = k::ja_node_count(data).map_err(|_| bad())? as usize;
    if n == 0 {
        return Err(bad());
    }
    let mut tags = vec![0; n];
    let mut values = vec![0; n];
    if k::ja_plan_columns(data, &mut tags, &mut values).map_err(|_| bad())? as usize != n {
        return Err(bad());
    }
    // Project the K node tape into exact_plan's public Rust variants.
    let mut stack = Vec::new();
    for (&tag, &x) in tags[1..].iter().zip(&values[1..]).rev() {
        let value = match tag {
            0 => Value::Number(f64::from_bits(x)),
            1 => Value::Bool(x != 0),
            2 => {
                let start = (x & u64::from(u32::MAX)) as usize;
                let end = start.checked_add((x >> 32) as usize).ok_or_else(bad)?;
                let text = data.get(start..end).ok_or_else(bad)?;
                Value::str(std::str::from_utf8(text).map_err(|_| bad())?)
            }
            3 => Value::Unit,
            4 => Value::Option(None),
            5 => Value::some(stack.pop().ok_or_else(bad)?),
            6 | 7 => {
                let count = usize::try_from(x).map_err(|_| bad())?;
                let start = stack.len().checked_sub(count).ok_or_else(bad)?;
                let children = stack.drain(start..).rev().collect();
                if tag == 6 {
                    Value::list(children)
                } else {
                    Value::record(children)
                }
            }
            _ => return Err(bad()),
        };
        stack.push(value);
    }
    stack.reverse();
    Ok(stack)
}
fn binding_fault() -> RuntimeFault {
    RuntimeFault::RuntimeError {
        detail: "invalid K dispatcher response".into(),
    }
}
fn checked<T, E>(result: Result<T, E>) -> Result<T, RuntimeFault> {
    result.map_err(|_| binding_fault())
}
fn require(success: bool) -> Result<(), RuntimeFault> {
    success.then_some(()).ok_or_else(binding_fault)
}
fn read_config(s: &mut k::host::Session) -> Result<EngineConfig, RuntimeFault> {
    let mut words = [0; 7];
    require(checked(s.config(0, &mut words))?)?;
    Ok(EngineConfig {
        memory_limit_bytes: words[0] as usize,
        runaway_timeout_ms: words[1],
        max_stack_bytes: words[2] as usize,
        disable_eval: words[3] != 0,
        freeze_intrinsics: words[4] != 0,
        agent_seed: (words[5] != 0).then_some(words[6]),
    })
}
pub struct StatelessDispatcher<E, F> {
    factory: F,
    engine: Option<E>,
    module_sizes: (usize, usize),
    shapes: Vec<Shape>,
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
        let mut s = checked(k::host::Session::new(1))?;
        checked(s.create(0))?;
        let words = [
            config.memory_limit_bytes as u64,
            config.runaway_timeout_ms,
            config.max_stack_bytes as u64,
            config.disable_eval as u64,
            config.freeze_intrinsics as u64,
            config.agent_seed.is_some() as u64,
            config.agent_seed.unwrap_or_default(),
        ];
        require(checked(s.configure(
            0,
            &words,
            module.name.as_bytes(),
            &module.bytes,
            module.format as u32,
        ))?)?;
        require(checked(s.factory_request(0))? == 2)?;
        let engine = factory(&read_config(&mut s)?);
        require(checked(s.init(0, engine.is_ok()))? == engine.is_ok())?;
        let engine = Some(engine?);
        let mut shapes = Vec::new();
        for (key, value) in signatures {
            let mut handle = |shape| -> Result<u32, RuntimeFault> {
                let id = checked(u32::try_from(shapes.len()))?;
                require(id != u32::MAX)?;
                shapes.push(shape);
                Ok(id)
            };
            let args = value
                .args
                .into_iter()
                .map(&mut handle)
                .collect::<Result<Vec<_>, _>>()?;
            let result = value.result.map(handle).transpose()?.unwrap_or(u32::MAX);
            require(checked(s.signature(0, key.as_bytes(), &args, result))?)?;
        }
        Ok(Self {
            factory,
            engine,
            module_sizes: (module.name.len(), module.bytes.len()),
            shapes,
            records: Vec::new(),
            session: s.into(),
        })
    }
    pub fn answer<C>(&mut self, call: &Call<C>) -> Reply {
        self.dispatch(call)
            .unwrap_or_else(|fault| Reply::Called(Err(fault.to_call_failure(&call.source))))
    }
    fn dispatch<C>(&mut self, call: &Call<C>) -> Result<Reply, RuntimeFault> {
        let s = self.session.get_mut();
        let mut fault = None;
        let mut outcome = None;
        let mut action = checked(s.step(0, 0, &call.args, 0, false, 0, 0))?;
        loop {
            let mut dead = false;
            match action {
                1 | 4 => dead = self.engine.as_ref().ok_or_else(binding_fault)?.is_retired(),
                2 => {
                    self.engine = None;
                    match (self.factory)(&read_config(s)?) {
                        Ok(vm) => self.engine = Some(vm),
                        Err(e) => fault = Some(e),
                    }
                }
                3 => {
                    let index = checked(s.find(0, call.source.as_bytes()))?;
                    let signature = if index == u32::MAX {
                        None
                    } else {
                        let arity = checked(s.arity(0, index))? as usize;
                        require(arity <= self.shapes.len())?;
                        let mut ids = vec![0; arity];
                        let result = checked(s.shapes(0, index, &mut ids))?;
                        let get = |id: u32| {
                            self.shapes
                                .get(id as usize)
                                .cloned()
                                .ok_or_else(binding_fault)
                        };
                        Some(CallSignature {
                            args: ids.into_iter().map(get).collect::<Result<_, _>>()?,
                            result: (result != u32::MAX).then(|| get(result)).transpose()?,
                        })
                    };
                    let mut name = vec![0; self.module_sizes.0];
                    let mut bytes = vec![0; self.module_sizes.1];
                    let format = [
                        BytecodeFormat::QuickJsNg,
                        BytecodeFormat::Hermes,
                        BytecodeFormat::Ibex,
                    ]
                    .get(checked(s.module(0, &mut name, &mut bytes))? as usize)
                    .copied()
                    .ok_or_else(binding_fault)?;
                    let module = CompiledModule {
                        name: checked(String::from_utf8(name))?,
                        bytes,
                        format,
                    };
                    match self
                        .engine
                        .as_mut()
                        .ok_or_else(binding_fault)?
                        .call_stateless_bytes(&module, &call.source, &call.args, signature.as_ref())
                    {
                        Ok(value) => outcome = Some(value),
                        Err(e) => fault = Some(e),
                    }
                }
                5 => break,
                6 => {
                    self.engine = None;
                    break;
                }
                _ => return Err(binding_fault()),
            }
            action = checked(s.step(
                0,
                action,
                &[],
                fault.as_ref().map_or(0, |f| f.parts().0),
                dead,
                outcome.as_ref().map_or(0, |v| v.entropy_draws),
                outcome.as_ref().map_or(0, |v| v.engine_crossings),
            ))?;
        }
        let console_lines = outcome
            .as_mut()
            .map_or_else(Vec::new, |v| std::mem::take(&mut v.console_lines));
        let mut lines = Vec::new();
        for line in &console_lines {
            lines.extend_from_slice(&(checked(u32::try_from(line.len()))?).to_le_bytes());
            lines.extend_from_slice(line.as_bytes())
        }
        if fault.is_none() && checked(s.pending_fault(0))? == 9 {
            fault = Some(bad())
        }
        let (_, num, text) = fault.as_ref().map_or((0, 0, ""), RuntimeFault::parts);
        require(checked(s.publish(
            0,
            call.source.as_bytes(),
            text.as_bytes(),
            &lines,
            num,
        ))?)?;
        let record = read_record(s, checked(u32::try_from(self.records.len()))?)?;
        let reply = match &record.fault {
            Some(f) => Err(f.to_call_failure(&record.source)),
            None => Ok(outcome.ok_or_else(binding_fault)?.value_bytes),
        };
        self.records.push(record);
        Ok(Reply::Called(reply))
    }
    pub fn records(&self) -> &[CallRecord] {
        let n = self.session.borrow_mut().records(0).unwrap_or_default();
        self.records.get(..n as usize).unwrap_or_default()
    }
    pub fn replacements(&self) -> u64 {
        self.session
            .borrow_mut()
            .replacements(0)
            .unwrap_or_default()
    }
    pub fn live_vm_count(&self) -> usize {
        let n = self.engine.as_ref().map_or(0, JsEngine::live_vm_count);
        self.session
            .borrow_mut()
            .live(0, n as u64)
            .unwrap_or_default() as usize
    }
}

// Materialize the borrowed Rust view from the published K record.
fn read_record(s: &mut k::host::Session, i: u32) -> Result<CallRecord, RuntimeFault> {
    let mut row = [0; 8];
    require(checked(s.read(0, i, &mut row))?)?;
    let size = row[5..]
        .iter()
        .try_fold(0u32, |n, &v| n.checked_add(u32::try_from(v).ok()?))
        .ok_or_else(binding_fault)?;
    let mut bytes = Vec::new();
    checked(bytes.try_reserve_exact(size as usize))?;
    bytes.resize(size as usize, 0);
    require(checked(s.text(0, i, &mut bytes))?)?;
    let (source, tail) = bytes.split_at(row[5] as usize);
    let (detail, mut lines) = tail.split_at(row[6] as usize);
    let detail = checked(String::from_utf8(detail.into()))?;
    use RuntimeFault::*;
    let fault = match row[2] {
        0 => None,
        1 => Some(MemoryLimitExceeded {
            limit_bytes: row[4] as usize,
        }),
        2 => Some(TurnTimeout { timeout_ms: row[4] }),
        3 => Some(ForbiddenGlobal { name: detail }),
        4 => Some(UnsettledMicrotask { detail }),
        5 => Some(RuntimeError { detail }),
        6 => Some(EngineRetired {
            prior_fault: detail,
        }),
        7 => Some(InvalidBytecode { detail }),
        8 => Some(UnknownExport { name: detail }),
        9 => Some(BadArguments { detail }),
        _ => return Err(binding_fault()),
    };
    let mut console_lines = Vec::new();
    while !lines.is_empty() {
        let (header, content) = lines.split_at_checked(4).ok_or_else(binding_fault)?;
        let n = u32::from_le_bytes(checked(header.try_into())?) as usize;
        let (text, tail) = content.split_at_checked(n).ok_or_else(binding_fault)?;
        console_lines.push(checked(String::from_utf8(text.into()))?);
        lines = tail;
    }
    Ok(CallRecord {
        source: checked(String::from_utf8(source.into()))?,
        entropy_draws: row[0],
        console_lines,
        fault,
        vm_retired: row[3] != 0,
        engine_crossings: checked(u32::try_from(row[1]))?,
    })
}

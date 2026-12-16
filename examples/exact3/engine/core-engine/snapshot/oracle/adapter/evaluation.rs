// Value, Routes and the physical Step callbacks still belong to the
// external providers. The K tables are the only indexes into these loans.
pub(super) struct EvalState {
    k: Rc<RefCell<ProjectionSession>>,
    pool: Vec<Value>,
    roots: RefCell<Vec<Value>>,
    routes: Option<Rc<Routes>>,
    index: Rc<PlanIndex>,
}

struct Payloads<T> {
    k: ProjectionSession,
    items: Vec<T>,
}

fn session_for_eval() -> Build<ProjectionSession> {
    let mut k = storage(ProjectionSession::new(1))?;
    storage(k.create(0))?;
    Ok(k)
}

impl<T> Payloads<T> {
    fn new(count: usize) -> Build<Self> {
        let mut k = session_for_eval()?;
        accepted(k.cache_init(0, word(count)?))?;
        Ok(Self { k, items: vec![] })
    }
}

impl EvalState {
    fn new(index: Rc<PlanIndex>, routes: Option<Rc<Routes>>, now: f64) -> Build<Self> {
        let mut k = session_for_eval()?;
        let count = index.plan.derives.len();
        accepted(k.hold(0, word(count)?, routes.is_some() as u32, now))?;
        if index.const_derives.get().is_none() {
            let cache = Payloads::new(count)?;
            index.const_derives.get_or_init(|| RefCell::new(cache));
        }
        Ok(Self {
            k: Rc::new(RefCell::new(k)),
            pool: vec![Value::Unit, Value::Bool(false), Value::Bool(true), Value::NONE],
            roots: RefCell::new(vec![]),
            routes,
            index,
        })
    }

    fn set_slot(&mut self, id: usize, v: Value) -> Build<()> {
        let h = lend(&mut self.pool, v)?;
        accepted(self.k.borrow_mut().write_slot(0, word(id)?, h))
    }

    fn slot(&self, id: usize) -> Option<&Value> {
        let h = self.k.borrow_mut().root_slot(0, id.try_into().ok()?).unwrap();
        self.pool.get(h.checked_sub(1)? as usize)
    }

    fn add_resource(&mut self, value: Option<Value>, placeholder: bool, pending: bool,
                    current: bool, failure: Option<String>) -> Build<()> {
        let h = value.map(|v| lend(&mut self.pool, v)).transpose()?.unwrap_or(0);
        let failure = failure.map(|message| lend(&mut self.pool, Value::some(Value::record(vec![
            Value::str("error"), Value::str(&message), Value::str(""),
        ])))).transpose()?.unwrap_or(0);
        accepted(self.k.borrow_mut().add_resource(0, h, failure, placeholder, pending, current))
    }

    fn resource(&self, id: u32, part: u32) -> (u32, Option<&Value>) {
        let reply = self.k.borrow_mut().resource(0, id, part).unwrap();
        let value = (reply as u32).checked_sub(1).map(|i| &self.pool[i as usize]);
        ((reply >> 32) as u32, value)
    }

    fn add_mutation(&mut self, pending: bool, failure: Value) -> Build<()> {
        let h = match failure {
            Value::Option(None) => 0,
            v => lend(&mut self.pool, v)?,
        };
        accepted(self.k.borrow_mut().add_mutation(0, pending, h))
    }

    fn mutation(&self, id: usize, query: u32) -> Value {
        let h = self.k.borrow_mut().mutation(0, id.try_into().unwrap_or(u32::MAX), query).unwrap();
        self.pool[h as usize - 1].clone()
    }

    fn tail(&mut self, index: u32, flags: [Value; 5]) -> Build<()> {
        let [a,b,c,d,e] = flags.map(|v| lend(&mut self.pool, v));
        accepted(self.k.borrow_mut().put_tail(0, index, a?, b?, c?, d?, e?))
    }

    fn eval_in(&self, plan: &Plan, code: Code, frames: Frames<'_>) -> Build<Value> {
        self.evaluate(plan, code, frames, false)
    }

    fn eval_tracking_in(&self, plan: &Plan, code: Code, frames: Frames<'_>) -> Build<SsrEvalOutcome> {
        let value = self.evaluate(plan, code, frames, true)?;
        let mut k = self.k.borrow_mut();
        let mut reads = vec![];
        for i in 0..storage(k.read_count(0))? {
            let read = storage(k.read_at(0, i))?;
            reads.push((Opcode::from_wire((read >> 32) as u8).unwrap(), read & 0xffff_ffff));
        }
        Ok(SsrEvalOutcome { value, reads })
    }

    fn evaluate(&self, plan: &Plan, code: Code, frames: Frames<'_>, tracking: bool) -> Build<Value> {
        let mut extra = None;
        let mut scope = DevScope { state: self, plan, frames, extra: &mut extra, inner: false };
        scope.job(code, tracking, None).map_err(|err| match err {
            EvalFailure::Run(trap) => format!("{trap:?}"),
            EvalFailure::Message(message) => message,
        })
    }
}

enum EvalFailure {
    Run(Trap),
    Message(String),
}

impl From<String> for EvalFailure {
    fn from(message: String) -> Self { Self::Message(message) }
}

struct DevScope<'a> {
    plan: &'a Plan,
    state: &'a EvalState,
    frames: Frames<'a>,
    extra: &'a mut Option<Payloads<Rc<[Step]>>>,
    inner: bool,
}

impl DevScope<'_> {
    fn track(&self, op: u32, id: u32, pc: usize) -> Result<(), Trap> {
        accepted(self.state.k.borrow_mut().track(0, self.inner, op, id))
            .map_err(|_| Trap::Malformed { pc })
    }

    fn job(&mut self, code: Code, tracking: bool, derive: Option<(u32,usize)>) -> Result<Value, EvalFailure> {
        let index = &self.state.index;
        let plan = if std::ptr::eq(self.plan, index.plan.as_ref()) { 1 } else { 2 };
        let pk = index.pk_finds.get(&(code.offset, code.len));
        let k = &self.state.k;
        let leaf = self.frames.map_or(0, |(_, id)| id);
        let action = handle(k.borrow_mut().evaluate(0, plan, leaf, code.offset, code.len,
                                                   pk.is_some() as u32, tracking))?;
        let result = self.drive(action, pk, derive);
        accepted(k.borrow_mut().finish(0))?;
        result
    }

    // Per-job loans use one-based handles. Probe steps share a separate
    // local table across the key run and the list derive.
    fn drive(&mut self, mut action: u32, pk: Option<&index::PkFind>,
             derive: Option<(u32,usize)>) -> Result<Value, EvalFailure> {
        let mut scratch = None;
        let mut values = Vec::<Value>::new();
        let mut programs = Vec::<Rc<[Step]>>::new();
        let mut failures = vec![];
        let k = &self.state.k;
        loop {
            let mut request = [0;9];
            accepted(k.borrow_mut().request(0, &mut request))?;
            let [program, key, list, answer, extra, leaf, offset, len, plan] = request;
            let frames = self.frames.map(|(p,_)| (p,leaf));
            let mut scope = DevScope {
                state:self.state, plan:self.plan, frames, inner:self.inner,
                extra: if extra == 2 { &mut scratch } else { &mut *self.extra },
            };
            let mut error = 0;
            let value = match action {
                1 => {
                    let steps = &pk.filter(|_| program == 1).ok_or("missing key program".to_string())?.key_steps;
                    match run(steps, scope.plan, &mut scope) {
                        Ok(v) if v.as_str().is_some() => lend(&mut values, v)?,
                        _ => 0,
                    }
                }
                2 => match scope.derive(pk.unwrap().list_derive_id, 0) {
                    Ok(v) => lend(&mut values, v)?,
                    Err(_) => 0,
                },
                3 => {
                    let pk = pk.unwrap();
                    let key = values[key as usize - 1].as_str().unwrap();
                    let list = &values[list as usize - 1];
                    self.state.index.try_pk_lookup(pk.list_derive_id, pk.field_idx, list, key)
                        .map(|v| lend(&mut values, v)).transpose()?.unwrap_or(0)
                }
                4 | 5 => {
                    let code = Code { offset, len };
                    let steps = match derive {
                        Some((id,pc)) => scope.derive_steps(id, pc, plan == 1).map_err(EvalFailure::Run),
                        None if action == 4 => self.state.index.steps(code).map_err(EvalFailure::Message),
                        None => index::lower(self.plan.code(code)).map_err(EvalFailure::Message),
                    };
                    match steps {
                        Ok(s) => lend(&mut programs,s)?,
                        Err(e) => { error = lend(&mut failures,e)?; 0 }
                    }
                }
                6 => match run(&programs[program as usize - 1], scope.plan, &mut scope) {
                    Ok(v) => lend(&mut values, v)?,
                    Err(e) => { error = lend(&mut failures,EvalFailure::Run(e))?; 0 }
                },
                7 => return Ok(values.swap_remove(answer as usize - 1)),
                8 => return Err(failures.swap_remove(answer as usize - 1)),
                _ => return Err("invalid evaluation request".to_string().into()),
            };
            action = handle(k.borrow_mut().advance(0,value,error))?;
        }
    }

    fn choose(&mut self, id: u32, same: bool, find: bool, completed: u32, pc: usize)
        -> Result<(u32,u32,u32), Trap> {
        let malformed = || Trap::Malformed { pc };
        let component = self.binding(6,id).map_or(0, |n| (n+1) as u32);
        let idx = id as usize;
        let index = &self.state.index;
        let owned = self.plan.derives.get(idx).is_some_and(|d| d.owner.is_some());
        let constant = index.is_const_derive.get(idx).copied().unwrap_or(false);
        let compiled = index.derives.get(idx).and_then(Option::as_ref).map_or(0, |_| id + 1);
        let persistent = index.const_derives.get().unwrap().borrow_mut().k
            .cached(0,id).map_err(|_| malformed())?;
        let root = self.state.k.borrow_mut().cached(0,id).map_err(|_| malformed())?;
        if self.extra.is_none() {
            *self.extra = Some(Payloads::new(self.plan.derives.len()).map_err(|_| malformed())?);
        }
        let mut dst = [0;2];
        let source = self.extra.as_mut().unwrap().k.choose(0, id, component, compiled,
            persistent, root, completed, same, owned, constant, find, &mut dst)
            .map_err(|_| malformed())?;
        Ok((source,dst[0],dst[1]))
    }

    fn derive_steps(&mut self, id: u32, pc: usize, same: bool) -> Result<Rc<[Step]>,Trap> {
        let (source,_,h) = self.choose(id,same,false,0,pc)?;
        let extra = self.extra.as_mut().unwrap();
        let bad = || Trap::Malformed { pc };
        match source {
            4 => Ok(self.state.index.derives[h as usize - 1].as_ref().unwrap().clone()),
            5 => Ok(extra.items[h as usize - 1].clone()),
            6 => {
                let steps = index::lower(self.plan.code(self.plan.derives[id as usize].body))
                    .map_err(|_|bad())?;
                let handle = lend(&mut extra.items,steps.clone()).map_err(|_|bad())?;
                accepted(extra.k.remember(0,id,handle)).map_err(|_|bad())?;
                Ok(steps)
            }
            _ => Err(bad()),
        }
    }

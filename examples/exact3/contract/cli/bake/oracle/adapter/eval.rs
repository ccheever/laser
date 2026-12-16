fn words(input: impl IntoIterator<Item = u32>) -> Vec<u8> {
    input.into_iter().flat_map(u32::to_le_bytes).collect()
}
fn word(data: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(data[at..at + 4].try_into().unwrap())
}
fn wide(data: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(data[at..at + 8].try_into().unwrap())
}
fn invoke(
    f: fn(&[u8], &mut [u8]) -> Result<i64, cli_k::LaserError>,
    input: &[u8],
    cap: usize,
) -> Vec<u8> {
    let mut d = vec![0; cap];
    let len = f(input, &mut d).unwrap();
    d.truncate(usize::try_from(len).expect("invalid K bake loan"));
    d
}

// Only the producers can lend VM steps, Values, routes and failure text.
// K owns their associations, settings, resource flags and memo validity.
struct BakeEval {
    slots: Vec<Value>,
    routes: Option<Rc<Routes>>,
    now_ms: f64,
    derives: Vec<Option<Rc<[Step]>>>,
    state: RefCell<Vec<u8>>,
    payloads: RefCell<Vec<Value>>,
    answers: Vec<Value>,
    failures: Vec<(String, String, String)>,
}
impl BakeEval {
    fn new(
        plan: &Plan,
        options: &BootOptions,
        routes: Option<Rc<Routes>>,
        derives: Vec<Option<Rc<[Step]>>>,
    ) -> Self {
        let n = plan.resources.len();
        let mut data = vec![0; 8];
        for v in [
            options.viewport.width,
            options.viewport.height,
            options.epoch_at_zero,
            options.utc_offset,
        ] {
            data.extend(v.to_le_bytes());
        }
        data.extend(options.root_font_size.to_le_bytes());
        data.extend(u32::try_from(n).unwrap().to_le_bytes());
        data.resize(48 + 16 * n, 0);
        for (i, d) in plan.derives.iter().enumerate() {
            let steps = derives[i].as_ref().map_or(!0, |_| i as u32);
            data.extend(words([d.owner.map_or(!0, |x| x.0), steps, !0]));
        }
        let eval = Self {
            slots: vec![Value::Unit; plan.slots.len()],
            routes,
            now_ms: 0.,
            derives,
            state: RefCell::new(data),
            payloads: RefCell::new(vec![]),
            answers: vec![Value::Unit; n],
            failures: vec![],
        };
        eval.change([4, 0, 0, 0, 0]);
        eval
    }
    fn request(&self, header: [u32; 5]) -> Vec<u8> {
        let mut b = words(header);
        let state = self.state.borrow();
        b.extend_from_slice(&state);
        invoke(cli_k::cli_bake_turn, &b, state.len())
    }
    fn change(&self, header: [u32; 5]) {
        let data = self.request(header);
        self.state.replace(data);
    }
    fn reset(&self) {
        self.change([9, 0, 0, 0, 0]);
        self.payloads.borrow_mut().clear();
    }
    fn handle(&mut self, i: usize, value: Option<Value>) -> u32 {
        value.map_or(!0, |v| {
            let id = u32::try_from(i).unwrap();
            self.answers[i] = v;
            id
        })
    }
    fn put(
        &mut self,
        i: usize,
        v: Option<Value>,
        flags: u32,
        failure: Option<(String, String, String)>,
    ) {
        let id = self.handle(i, v);
        let fault = failure.map_or(!0, |x| {
            let at = u32::try_from(self.failures.len()).unwrap();
            self.failures.push(x);
            at
        });
        self.change([5, i as u32, id, fault, flags]);
    }
    fn row(&self, i: usize) -> Vec<u8> {
        self.request([6, i.try_into().unwrap_or(!0), 0, 0, 0])
    }
    fn resource_at(&self, i: usize) -> Option<&Value> {
        self.answers.get(word(&self.row(i), 0) as usize)
    }
    fn pending_column(&self) -> Vec<bool> {
        self.request([7, 0, 0, 0, 0])
            .iter()
            .map(|&x| x != 0)
            .collect()
    }
    fn snapshot(&self) -> Vec<Option<Value>> {
        self.request([8, 0, 0, 0, 0])
            .chunks_exact(4)
            .map(|p| self.answers.get(word(p, 0) as usize).cloned())
            .collect()
    }
    fn save(&self, i: usize, v: &Value) {
        let id = self.slots.len() + i;
        self.change([10, i as u32, u32::try_from(id).unwrap(), 0, 0]);
        if word(&self.request([11, i as u32, 0, 0, 0]), 0) != 0 {
            return;
        }
        let mut values = self.payloads.borrow_mut();
        values.resize(self.derives.len(), Value::Unit);
        values[i] = v.clone();
    }
    fn eval_derive(&self, plan: &Plan, index: usize) -> Result<Value, Trap> {
        let reply = self.request([11, index as u32, 0, 0, 0]);
        let id = word(&reply, 4) as usize;
        match word(&reply, 0) {
            0 => Ok(self.payloads.borrow()[id - self.slots.len()].clone()),
            4 => {
                let mut scope = BakeScope {
                    plan,
                    state: self,
                    frames: &LiveFrames::default(),
                    live: 0,
                    depth: 0,
                };
                let steps = self.derives[id].as_ref().unwrap();
                let result = run(steps, plan, &mut scope)?;
                self.save(index, &result);
                Ok(result)
            }
            _ => Err(Trap::Malformed { pc: 0 }),
        }
    }
    pub(super) fn eval_in(
        &self,
        plan: &Plan,
        code: Code,
        frames: &LiveFrames,
    ) -> Result<Value, Trap> {
        let steps = lower(plan.code(code)).map_err(|_| Trap::Malformed { pc: 0 })?;
        let mut scope = BakeScope {
            plan,
            state: self,
            frames,
            live: !0,
            depth: 0,
        };
        run(&steps, plan, &mut scope)
    }
}
struct BakeScope<'a> {
    plan: &'a Plan,
    state: &'a BakeEval,
    frames: &'a LiveFrames,
    live: u32,
    depth: usize,
}

impl BakeScope<'_> {
    fn dispatch(
        &self,
        op: u32,
        index: u32,
        pc: usize,
        depth: usize,
    ) -> Result<Option<Value>, Trap> {
        let mut b = words([
            op,
            index,
            self.depth as u32,
            depth.try_into().unwrap_or(!0),
            pc as u32,
            (pc as u64 >> 32) as u32,
            self.state.slots.len() as u32,
            self.state.derives.len() as u32,
            self.live,
        ]);
        let state = self.state.state.borrow();
        b.extend_from_slice(&state[48 + 16 * word(&state, 44) as usize..]);
        drop(state);
        b.extend(words(0..self.state.slots.len() as u32));
        b.extend_from_slice(&self.frames.raw);
        let reply = invoke(cli_k::cli_bake_live, &b, 20);
        let id = word(&reply, 4) as usize;
        let pc = wide(&reply, 12) as usize;
        let mut inner = BakeScope {
            plan: self.plan,
            state: self.state,
            frames: self.frames,
            live: word(&reply, 8),
            depth: self.depth + 1,
        };
        match word(&reply, 0) {
            0 => {
                let n = self.state.slots.len();
                let base = n + self.state.derives.len();
                Ok(Some(if id < n {
                    self.state.slots[id].clone()
                } else if id < base {
                    self.state.payloads.borrow()[id - n].clone()
                } else {
                    self.frames.values[id - base].clone()
                }))
            }
            2 => Ok(None),
            4 => {
                let code = self.plan.code(self.frames.codes[id]);
                let steps = lower(code).map_err(|_| Trap::Malformed { pc })?;
                run_at_depth(&steps, self.plan, &mut inner, depth + 1).map(Some)
            }
            5 => {
                let steps = self.state.derives[id].as_ref().unwrap();
                let result = run(steps, self.plan, &mut inner)?;
                self.state.save(index as usize, &result);
                Ok(Some(result))
            }
            7 => Err(Trap::CallDepth { pc }),
            _ => Err(Trap::Malformed { pc }),
        }
    }
    fn read_part(&self, i: usize, op: u8) -> Result<Value, Trap> {
        let row = self.state.row(i);
        let id = word(&row, 0) as usize;
        let failed = self.state.failures.get(word(&row, 4) as usize);
        let mut b = vec![
            op,
            (id < self.state.answers.len()) as u8,
            row[8],
            row[12],
            failed.is_some() as u8,
        ];
        if let Some((code, msg, why)) = failed {
            for text in [code, msg, why] {
                b.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
                b.extend(text.as_bytes());
            }
        }
        let d = invoke(cli_k::cli_bake_read, &b, b.len() + 5);
        if d[0] == 1 {
            return Ok(self.state.answers[id].clone());
        }
        Ok(Value::from_bytes(&d[1..]).unwrap())
    }
}
impl Scope for BakeScope<'_> {
    fn routes(&self) -> Option<&Routes> {
        self.state.routes.as_deref()
    }
    fn clock(&mut self) -> Option<f64> {
        Some(self.state.now_ms)
    }
    fn slot(&mut self, slot: SlotsId, pc: usize) -> Result<Value, Trap> {
        self.dispatch(0, slot.0, pc, 0)?
            .ok_or(Trap::Malformed { pc })
    }
    fn component_prop(
        &mut self,
        _: &Plan,
        index: u32,
        pc: usize,
        depth: usize,
    ) -> Result<Option<Value>, Trap> {
        self.dispatch(2, index, pc, depth)
    }
    fn derive(&mut self, index: u32, pc: usize) -> Result<Value, Trap> {
        self.dispatch(1, index, pc, self.depth)?
            .ok_or(Trap::Malformed { pc })
    }
    fn resource(&mut self, index: u32, part: ResourcePart, _pc: usize) -> Result<Value, Trap> {
        self.read_part(index as usize, part as u8)
    }
    fn resource_failure(&mut self, index: usize, _pc: usize) -> Result<Value, Trap> {
        self.read_part(index, 9)
    }
    fn mutation(&mut self, _index: usize, _failed: bool, _pc: usize) -> Result<Value, Trap> {
        self.read_part(_index, 10)
    }
    fn mutation_failure(&mut self, index: usize, _pc: usize) -> Result<Value, Trap> {
        self.read_part(index, 11)
    }
    fn executable(&self, id: u32) -> Option<Rc<[Step]>> {
        let d = self.state.request([12, id, 0, 0, 0]);
        self.state.derives.get(word(&d, 4) as usize)?.clone()
    }
    fn cut(&self, region: Option<u32>) -> Option<u16> {
        self.frames
            .query(5, region.unwrap_or(!0), self.live)
            .map(|x| x.try_into().unwrap())
    }
    fn item(&self, depth: u16, pc: usize) -> Result<Value, Trap> {
        self.frames.borrow_value(6, depth, pc, self.live)
    }
    fn index(&self, depth: u16, pc: usize) -> Result<Value, Trap> {
        self.frames
            .query(7, depth as u32, self.live)
            .map(|x| Value::Number(x as f64))
            .ok_or(Trap::BadScope { pc, depth })
    }
    fn bound(&self, depth: u16, pc: usize) -> Result<Value, Trap> {
        self.frames.borrow_value(8, depth, pc, self.live)
    }
}

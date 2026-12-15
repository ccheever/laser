// Values stay in the evaluator's native representation. K issues and
// resolves one-based table handles over the life of this plan borrow.
struct ColdS0<'a> {
    plan: &'a Plan<'a>,
    values: RefCell<Vec<Value>>,
    slots: RefCell<Vec<u32>>,
    derives: RefCell<Vec<u32>>,
    nodes: Vec<u32>,
    arms: Vec<u32>,
}
struct S0Scope<'a>(&'a ColdS0<'a>);

impl Scope for S0Scope<'_> {
    fn slot(&mut self, slot: SlotsId, pc: usize) -> Result<Value, Trap> {
        let h = k::web_control_cache(0, 0, slot.0, 0, &mut self.0.slots.borrow_mut()).unwrap();
        self.0.value(h).ok_or(Trap::Malformed { pc })
    }
    fn derive(&mut self, index: u32, pc: usize) -> Result<Value, Trap> {
        let d = &self.0.plan.derives[index as usize];
        let flags = d.owner.is_some() as u8 | ((d.unsettled as u8) << 1);
        let h = k::web_control_cache(1, flags, index, 0, &mut self.0.derives.borrow_mut()).unwrap();
        if h == -1 {
            let val = self.0.eval(d.body).ok_or(Trap::Malformed { pc })?;
            self.0.store(&self.0.derives, index, val.clone());
            Ok(val)
        } else {
            self.0.value(h).ok_or(Trap::Malformed { pc })
        }
    }
    fn executable(&self, id: u32) -> Option<Rc<[Step]>> {
        let body = self.0.plan.derives.get(id as usize)?.body;
        lower_eval(self.0.plan.code(body)).ok().map(Rc::from)
    }
    fn cut(&self, _region: Option<u32>) -> Option<u16> {
        Some(0)
    }
}
impl<'a> ColdS0<'a> {
    fn value(&self, h: i64) -> Option<Value> {
        self.values
            .borrow()
            .get(usize::try_from(h - 1).ok()?)
            .cloned()
    }
    fn store(&self, cache: &RefCell<Vec<u32>>, index: u32, val: Value) {
        let mut values = self.values.borrow_mut();
        values.push(val);
        let h = u32::try_from(values.len()).unwrap();
        assert_eq!(
            k::web_control_cache(2, 0, index, h, &mut cache.borrow_mut()).unwrap(),
            i64::from(h)
        );
    }
    fn new(plan: &'a Plan<'a>) -> Option<Self> {
        if !k::web_control_initial(
            plan.facts.route_arms.is_some() as u8,
            (!plan.resources.is_empty()) as u8,
            0,
            0,
            0,
        )
        .unwrap()
        {
            return None;
        }
        let parent = |p: Option<NodesId>| p.map_or(0, |v| v.0 + 1);
        let arm = |a: Option<ArmsId>| a.map_or(0, |v| v.0 + 1);
        let nodes = plan
            .nodes
            .iter()
            .flat_map(|n| [parent(n.parent), arm(n.arm)])
            .collect();
        let mut arms = vec![0; 6 * plan.arms.len()];
        for (id, r) in plan.regions.iter().enumerate() {
            let kind = match r.kind {
                RegionKind::When => 1,
                RegionKind::Match => 2,
                _ => 0,
            };
            for (j, a) in r.arms.iter().enumerate() {
                let off = 6 * a.0 as usize;
                arms[off..off + 6].copy_from_slice(&[
                    parent(r.parent),
                    arm(r.arm),
                    kind,
                    plan.route_arm(id as u32).is_some() as u32,
                    j as u32,
                    id as u32 + 1,
                ]);
            }
        }
        let s0 = Self {
            plan,
            nodes,
            arms,
            slots: RefCell::new(vec![0; plan.slots.len()]),
            derives: RefCell::new(vec![0; plan.derives.len()]),
            values: RefCell::default(),
        };
        for (i, s) in plan.slots.iter().enumerate() {
            if !k::web_control_initial(
                1,
                0,
                (plan.router == Some(SlotsId(i as u32))) as u8,
                s.owner.is_some() as u8,
                s.persist as u8,
            )
            .unwrap()
            {
                continue;
            }
            if let Some(v) = s0.evaluate(s.init, 1) {
                s0.store(&s0.slots, i as u32, v);
            }
        }
        Some(s0)
    }
    fn eval(&self, code: Code) -> Option<Value> {
        self.evaluate(code, 0)
    }
    fn evaluate(&self, code: Code, init: u8) -> Option<Value> {
        for ins in active::walk(self.plan, vec![code]) {
            let arg = *ins.args.first().unwrap_or(&0) as usize;
            let mut flags = self.slots.borrow().get(arg).is_some_and(|h| *h != 0) as u8;
            if let Some(d) = self.plan.derives.get(arg) {
                flags |= 2 | ((d.owner.is_some() as u8) << 2) | ((d.unsettled as u8) << 3);
            }
            if !k::web_control_pure(ins.op as u8, arg as u8, flags, init).unwrap() {
                return None;
            }
        }
        let steps = lower_eval(self.plan.code(code)).ok()?;
        eval_run(&steps, self.plan, &mut S0Scope(self)).ok()
    }
    fn absent(&self, parent: Option<NodesId>, arm: Option<ArmsId>) -> bool {
        let mut state = [
            parent.map_or(0, |p| p.0 + 1),
            arm.map_or(0, |a| a.0 + 1),
            0,
            0,
            0,
        ];
        let mut reply = 5;
        loop {
            let h = k::web_control_guard(&self.nodes, &self.arms, reply, &mut state).unwrap();
            match h {
                -1 => return true,
                0 => return false,
                n if n > 0 => {
                    let code = self.plan.regions[(n - 1) as usize].subject;
                    reply = match self.eval(code) {
                        Some(Value::Bool(false)) => 1,
                        Some(Value::Bool(true)) => 2,
                        Some(Value::Option(None)) => 3,
                        Some(Value::Option(Some(_))) => 4,
                        _ => 0,
                    };
                }
                _ => panic!("invalid control ancestry"),
            }
        }
    }
}

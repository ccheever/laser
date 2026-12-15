// Values stay in the evaluator's native representation. K issues and
// resolves one-based table handles over the life of this plan borrow.
struct ColdS0<'a> {
    plan: &'a Plan<'a>,
    values: RefCell<Vec<Vec<u8>>>,
    slots: RefCell<Vec<u32>>,
    derives: RefCell<Vec<u32>>,
    nodes: Vec<u32>,
    header: Vec<u8>,
    arms: Vec<u32>,
}
impl<'a> ColdS0<'a> {
    fn value(&self, h: i64) -> Option<Vec<u8>> {
        self.values
            .borrow()
            .get(usize::try_from(h - 1).ok()?)
            .cloned()
    }
    fn store(&self, cache: &RefCell<Vec<u32>>, index: u32, val: Vec<u8>) {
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
        let header = [
            plan.strings.len(),
            plan.slots.len(),
            plan.derives.len(),
            plan.types.len(),
            plan.resources.len(),
            plan.mutations.len(),
        ]
        .into_iter()
        .chain(plan.types.iter().map(|t| t.fields.len as usize))
        .flat_map(|n| u32::try_from(n).unwrap().to_le_bytes())
        .collect();
        let s0 = Self {
            header,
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
    fn eval(&self, code: Code) -> Option<Vec<u8>> {
        self.evaluate(code, 0)
    }
    fn evaluate(&self, code: Code, init: u8) -> Option<Vec<u8>> {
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
        self.run(code)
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
                    reply = self.eval(code).map_or(0, |v| {
                        k::web_control_value(v[0], v.get(1).copied().unwrap_or(0)).unwrap()
                    });
                }
                _ => panic!("invalid control ancestry"),
            }
        }
    }
}
// This driver lends evaluator wire values. It never materializes a
// Rust Value, lowers a Rust Step or evaluates a guard itself.
use crate::control_ffi::evaluator::ffi as ce;
impl ColdS0<'_> {
    fn run(&self, code: Code) -> Option<Vec<u8>> {
        let raw = self.plan.code(code);
        let mut steps = vec![0u64; raw.len() * 2];
        let n = ce::ce_lower(raw, &mut steps).unwrap();
        if n >> 32 != 0 {
            return None;
        }
        steps.truncate(2 * n as usize);
        let mut state = [0u64; 17];
        state[1] = n;
        let mut reply = vec![14, 0, 0, 0, 0]; // Empty outer locals.
        let mut heap = vec![0; 8192];
        let mut mem = vec![0; 1024];
        let mut saved = vec![0; 1024];
        let mut tmp = vec![0; 4096];
        let mut aux = vec![0; 2048];
        let mut text = vec![0; 4096];
        let mut schema = vec![0; 4096];
        loop {
            let mut before = state;
            assert!(ce::ce_rebase(&mut before, &mem, &mut saved).unwrap());
            let status = ce::ce_drive(
                &steps,
                &self.header,
                &reply,
                &mut state,
                &mut mem,
                &mut heap,
                &mut tmp,
                &mut aux,
                &mut text,
                &mut schema,
            )
            .unwrap();
            let index = state[12] as u32;
            match k::web_control_request(status).unwrap() {
                1 => return Some(heap[index as usize..state[13] as usize].to_vec()),
                2 => {
                    let s = self.plan.str(exact_plan::StrId(index));
                    reply.clear();
                    reply.push(2);
                    reply.extend_from_slice(&u32::try_from(s.len()).unwrap().to_le_bytes());
                    reply.extend_from_slice(s.as_bytes());
                }
                3 => {
                    let h =
                        k::web_control_cache(0, 0, index, 0, &mut self.slots.borrow_mut()).unwrap();
                    reply = self.value(h)?;
                }
                4 => {
                    let d = self.plan.derives.get(index as usize)?;
                    let flags = d.owner.is_some() as u8 | ((d.unsettled as u8) << 1);
                    let h =
                        k::web_control_cache(1, flags, index, 0, &mut self.derives.borrow_mut())
                            .unwrap();
                    reply = if h == -1 {
                        let val = self.evaluate(d.body, 0)?;
                        self.store(&self.derives, index, val.clone());
                        val
                    } else {
                        self.value(h)?
                    };
                }
                request @ (5 | 6) => {
                    if request == 5 {
                        mem.resize(mem.len().checked_mul(2)?, 0)
                    } else {
                        heap.resize(heap.len().checked_mul(2)?, 0);
                        tmp.resize(tmp.len().checked_mul(2)?, 0);
                        aux.resize(aux.len().checked_mul(2)?, 0);
                        text.resize(text.len().checked_mul(2)?, 0);
                        schema.resize(schema.len().checked_mul(2)?, 0);
                    }
                    state = before;
                    assert!(ce::ce_rebase(&mut state, &saved, &mut mem).unwrap());
                    saved.resize(mem.len(), 0);
                }
                _ => return None,
            }
        }
    }
}

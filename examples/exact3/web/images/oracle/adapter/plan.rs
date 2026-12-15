// Plan facts are an immutable transport. Row 0 represents an absent reference.
struct ImagePlan<'a, 'p> {
    plan: &'a Plan<'p>,
    rows: Vec<[u32; 8]>,
    text: Vec<u8>,
    codes: BTreeMap<(u32, u32), u32>,
}

fn arm(a: Option<ArmsId>) -> u32 {
    a.map_or(0, |x| x.0 + 1)
}

impl<'a, 'p> ImagePlan<'a, 'p> {
    fn new(plan: &'a Plan<'p>) -> Self {
        Self {
            plan,
            rows: vec![[0; 8]],
            text: vec![],
            codes: Default::default(),
        }
    }
    fn push(&mut self, row: [u32; 8]) -> u32 {
        let at = self.rows.len().try_into().unwrap();
        self.rows.push(row);
        at
    }
    fn string(&mut self, s: &str) -> (u32, u32) {
        let at = self.text.len().try_into().unwrap();
        self.text.extend(s.as_bytes());
        (at, s.len().try_into().unwrap())
    }
    fn code(&mut self, code: Code) -> u32 {
        let key = (code.offset, code.len);
        if let Some(&id) = self.codes.get(&key) {
            return id;
        }
        let p = self.plan;
        let ins = instructions(p.code(code))
            .collect::<Result<Vec<_>, _>>()
            .unwrap_or_default();
        let id = self.push([15, ins.len() as u32, code.offset, code.len, 0, 0, 0, 0]);
        self.codes.insert(key, id);
        for i in ins {
            let a = i.args[0] as u32;
            let (extra, n) = match i.op {
                Opcode::Str => self.string(p.str(StrId(a))),
                Opcode::Record => (p.type_(TypesId(a)).fields.len, 0),
                Opcode::Call => (
                    Stdlib::from_wire(a as u8).map_or(u32::MAX, |f| f.arity() as u32),
                    0,
                ),
                _ => (0, 0),
            };
            self.push([
                16,
                i.op as u32,
                i.pc as u32,
                a,
                i.args[1] as u32,
                i.args[2] as u32,
                extra,
                n,
            ]);
        }
        id
    }
    fn value(&mut self, rid: u32, value: &Value, path: u32) {
        match value {
            Value::Option(Some(inner)) => self.value(rid, inner, path),
            Value::List(items) => {
                for item in items.iter() {
                    self.value(rid, item, path)
                }
            }
            Value::Record(fields) => {
                for (index, item) in fields.iter().enumerate() {
                    let child = self.push([14, path, index as u32, 0, 0, 0, 0, 0]);
                    self.value(rid, item, child)
                }
            }
            _ => {
                if let Some(s) = value.as_str() {
                    let (off, len) = self.string(s);
                    self.push([13, rid, off, len, path, 0, 0, 0]);
                }
            }
        }
    }
    fn encode(mut self, seeds: &[(Code, Option<ArmsId>)]) -> (Vec<u8>, Vec<u8>) {
        let p = self.plan;
        for &(expr, owner) in seeds {
            let code = self.code(expr);
            self.push([1, code, arm(owner), 0, 0, 0, 0, 0]);
        }
        for (i, d) in p.derives.iter().enumerate() {
            let code = self.code(d.body);
            let (def, index) = p
                .component_prop(i as u32)
                .map_or((0, 0), |(d, i)| (d.0 + 1, i));
            self.push([2, i as u32, code, arm(d.owner), def, index, 0, 0]);
        }
        for (i, s) in p.slots.iter().enumerate() {
            let code = self.code(s.init);
            self.push([3, i as u32, code, arm(s.owner), 0, 0, 0, 0]);
        }
        for (i, a) in p.actions.iter().enumerate() {
            let code = self.code(a.body);
            self.push([4, i as u32, code, a.writes.len, 0, 0, 0, 0]);
            for w in a.writes.iter() {
                self.push([5, i as u32, p.writes[w.0 as usize].slot.0, 0, 0, 0, 0, 0]);
            }
        }
        for (site, node) in p.view_nodes() {
            for hid in node.handlers.iter() {
                let h = p.handler(hid);
                for (idx, arg) in h.args.iter().enumerate() {
                    let code = self.code(p.arg(arg).expr);
                    let owner = arm(crate::projection::enclosing_arm(p, NodesId(site as u32)));
                    self.push([6, h.action.0, idx as u32, code, owner, 0, 0, 0]);
                }
            }
        }
        for (i, u) in p.component_uses.iter().enumerate() {
            let uid = ComponentUsesId(i as u32);
            let owner = arm(u.arm.or_else(|| {
                u.parent
                    .and_then(|n| crate::projection::enclosing_arm(p, n))
            }));
            let slot = p
                .use_frame(uid)
                .and_then(|f| f.slot_arm)
                .map_or(0, |a| p.arm(a).region.0 + 1);
            self.push([7, uid.0 + 1, u.def.0 + 1, owner, slot, 0, 0, 0]);
            for (idx, arg) in u.args.iter().enumerate() {
                let code = self.code(p.arg(arg).expr);
                self.push([8, uid.0 + 1, idx as u32, code, 0, 0, 0, 0]);
            }
        }
        for uf in &p.component_use_frames {
            let u = p.component_use(uf.use_id);
            for (index, act) in uf.action_args.iter().enumerate() {
                let ua = p.component_use_action(act);
                let prop = p
                    .def_frame(u.def)
                    .and_then(|df| df.action_props.iter().nth(index))
                    .map_or(0, |a| a.0 + 1);
                let id = self.push([
                    9,
                    ua.target.0,
                    uf.use_id.0 + 1,
                    ua.curried.len,
                    prop,
                    0,
                    0,
                    0,
                ]);
                for (idx, arg) in ua.curried.iter().enumerate() {
                    let code = self.code(p.arg(arg).expr);
                    self.push([10, id, idx as u32, code, 0, 0, 0, 0]);
                }
            }
        }
        for (i, a) in p.arms.iter().enumerate() {
            let r = p.region(a.region);
            let owner = arm(crate::projection::enclosing_region_arm(p, &r));
            let code = self.code(r.subject);
            self.push([
                11,
                i as u32 + 1,
                a.region.0 + 1,
                r.kind as u32,
                owner,
                code,
                0,
                0,
            ]);
        }
        for (i, r) in p.resources.iter().enumerate() {
            self.push([
                12,
                i as u32,
                r.placeholder.map_or(0, |p| p.0 + 1),
                0,
                0,
                0,
                0,
                0,
            ]);
            for bytes in [r.initial, r.placeholder_value] {
                if bytes.len != 0 {
                    if let Ok(v) = Value::from_bytes(p.bytes(bytes)) {
                        self.value(i as u32, &v, 0)
                    }
                }
            }
        }
        (
            self.rows
                .into_iter()
                .flatten()
                .flat_map(u32::to_le_bytes)
                .collect(),
            self.text,
        )
    }
}

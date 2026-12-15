// Data transport between the sibling plan, bytecode, and event readers
// and the control group. Zero is absent. IDs address whole eight-word rows.
struct Input {
    words: Vec<u32>,
    origins: Vec<Option<Source>>,
}
impl Input {
    fn add(&mut self, row: [u32; 8], src: Option<Source>) -> u32 {
        let id = self.origins.len().try_into().unwrap();
        self.words.extend(row);
        self.origins.push(src);
        id
    }
    fn describe(plan: &Plan) -> Self {
        let mut input = Self {
            words: Vec::new(),
            origins: Vec::new(),
        };
        let nn = plan.nodes.len() as u32;
        let nr = plan.regions.len() as u32;
        let ns = plan.slots.len() as u32;
        let na = plan.actions.len() as u32;
        let region = |i: u32| 1 + nn + i;
        let slot = |i: u32| 1 + nn + nr + i;
        let action = |i: u32| 1 + nn + nr + ns + i;
        let cold = ColdS0::new(plan);
        let parent = |p: Option<NodesId>| p.map_or(0, |v| v.0 + 1);
        let arm = |a: Option<ArmsId>| a.map_or(0, |v| region(plan.arm(v).region.0));
        let inside = |p, a| {
            u32::from(plan.facts.route_arms.is_none() || crate::regions::included(plan, p, a))
                | u32::from(cold.as_ref().is_some_and(|s| s.absent(p, a))) << 3
        };
        input.add(
            [
                nn,
                nr,
                ns,
                na,
                plan.router.map_or(0, |s| slot(s.0)),
                plan.facts.route_arms.is_some() as u32,
                ABSENT as u32,
                0,
            ],
            None,
        );
        for (site, n) in plan.nodes.iter().enumerate() {
            let flags = inside(n.parent, n.arm)
                | u32::from(crate::admission::repeated(plan, n.parent, n.arm)) << 1
                | u32::from(
                    n.handlers
                        .iter()
                        .any(|id| plan.handler(id).event == EventKind::Press)
                        && crate::projection::nodes::plan_element(plan, &n)
                            .is_ok_and(|(tag, _)| tag == "button"),
                ) << 2;
            let node = if n.node_type == NodeType::TextInput as u8 {
                1
            } else if n.node_type == NodeType::Control as u8 {
                2
            } else {
                0
            };
            let kind = kind_code(
                node,
                if node == 2 {
                    literal_type(plan, site).unwrap_or("")
                } else {
                    ""
                },
            );
            input.add(
                [kind, flags, parent(n.parent), arm(n.arm), 0, 0, 0, 0],
                Some(Source::Node(site)),
            );
        }
        for (index, r) in plan.regions.iter().enumerate() {
            input.add(
                [
                    0,
                    inside(r.parent, r.arm),
                    parent(r.parent),
                    arm(r.arm),
                    0,
                    0,
                    0,
                    0,
                ],
                Some(Source::Region(index)),
            );
        }
        for (i, s) in plan.slots.iter().enumerate() {
            input.add(
                [s.owner.is_some() as u32, s.persist as u32, 0, 0, 0, 0, 0, 0],
                Some(Source::Slot(i as u32)),
            );
        }
        for (i, a) in plan.actions.iter().enumerate() {
            let code = active::walk(plan, vec![a.body]);
            let load = code.first().filter(|v| v.op == Opcode::LoadParam);
            let store = code.get(1).filter(|v| v.op == Opcode::StoreSlot);
            let ret = code.get(2).is_some_and(|v| v.op == Opcode::Return);
            input.add(
                [
                    a.params.len as u32,
                    code.len() as u32,
                    load.is_some() as u32,
                    load.map_or(0, |v| v.args[0] as u32),
                    store.map_or(0, |v| slot(v.args[0] as u32)),
                    ret as u32,
                    a.writes.len as u32,
                    a.writes
                        .iter()
                        .next()
                        .map_or(0, |w| slot(plan.write(w).slot.0)),
                ],
                Some(Source::Action(i as u32)),
            );
        }
        for (site, n) in plan.nodes.iter().enumerate() {
            let node = site as u32 + 1;
            for id in n.handlers.iter() {
                let h = plan.handler(id);
                let event = match h.event {
                    EventKind::Input => 1,
                    EventKind::Change => 2,
                    EventKind::Press => 3,
                    EventKind::Submit => 4,
                    EventKind::Key => 5,
                    EventKind::Keycapture => 6,
                    EventKind::Keyup => 7,
                    _ => 0,
                };
                let handler = input.add(
                    [
                        1,
                        node,
                        event,
                        action(h.action.0),
                        h.args.len as u32,
                        0,
                        0,
                        0,
                    ],
                    Some(Source::Handler(site, h.event)),
                );
                for code in active::handler_codes(plan, &h) {
                    for s in active::access(plan, code, Opcode::LoadSlot) {
                        input.add([6, handler, slot(s), 0, 0, 0, 0, 0], None);
                    }
                    for d in active::access(plan, code, Opcode::LoadDerive) {
                        for s in
                            active::access(plan, plan.derives[d as usize].body, Opcode::LoadSlot)
                        {
                            input.add([6, handler, slot(s), 1, 0, 0, 0, 0], None);
                        }
                    }
                }
            }
            for (b, code) in codes(plan, &n) {
                let prop = b.kind == BindingKind::Prop;
                let model = if prop && b.id == PropId::Checked as u16 {
                    1
                } else if prop && b.id == PropId::Value as u16 {
                    2
                } else {
                    0
                };
                let ops = active::walk(plan, vec![b.expr]);
                let load = ops
                    .first()
                    .filter(|o| o.op == Opcode::LoadSlot)
                    .map_or(0, |o| slot(o.args[0] as u32));
                let second = match ops.get(1) {
                    Some(o) if o.op == Opcode::Return => 1,
                    Some(o) if o.op == Opcode::Call && o.args[0] == Stdlib::ToString as u64 => 2,
                    _ => 0,
                };
                let attr = prop as u32
                    | (b.written as u32) << 1
                    | ((code == b.expr) as u32) << 2
                    | (exact_plan::bytecode::is_literal(plan, plan.code(b.expr)) as u32) << 3;
                let binding = input.add(
                    [
                        2,
                        node,
                        model,
                        load,
                        ops.len() as u32,
                        second,
                        ops.get(2).is_some_and(|o| o.op == Opcode::Return) as u32,
                        attr,
                    ],
                    Some(Source::binding(site, &b)),
                );
                for s in active::access(plan, code, Opcode::LoadSlot) {
                    input.add([7, binding, slot(s), 0, 0, 0, 0, 0], None);
                }
            }
        }
        for (i, a) in plan.actions.iter().enumerate() {
            for w in a.writes.iter() {
                input.add(
                    [
                        3,
                        action(i as u32),
                        slot(plan.write(w).slot.0),
                        0,
                        0,
                        0,
                        0,
                        0,
                    ],
                    None,
                );
            }
        }
        for a in plan
            .timers
            .iter()
            .map(|t| t.action)
            .chain(plan.module_events.iter().map(|m| m.action))
            .chain(plan.tools.iter().map(|t| t.action))
            .chain(plan.sequences.iter().filter_map(|s| s.ended))
        {
            input.add([4, action(a.0), 0, 0, 0, 0, 0, 0], None);
        }
        for m in plan.mutations.iter() {
            input.add(
                [
                    5,
                    slot(m.slot.0),
                    m.then.map_or(0, |a| action(a.0)),
                    0,
                    0,
                    0,
                    0,
                    0,
                ],
                None,
            );
        }
        for (index, r) in plan.regions.iter().enumerate() {
            for code in [r.subject, r.key] {
                for s in active::access(plan, code, Opcode::LoadSlot) {
                    input.add([8, region(index as u32), slot(s), 0, 0, 0, 0, 0], None);
                }
            }
        }
        input
    }
}

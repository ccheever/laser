use exact_plan::asm::Asm;
use exact_plan::builder::PlanBuilder;
use exact_plan::*;
include!("projection.rs");
include!("sample.rs");
include!("labels.rs");

fn literal(s: &[u8]) -> String {
    format!(
        "b\"{}\"",
        s.iter().map(|b| format!("\\x{b:02x}")).collect::<String>()
    )
}

fn vector(p: &Plan) {
    replay(p, 0);
    replay(p, 7);
}
fn replay(p: &Plan, op: u32) {
    let mut detail = String::new();
    let [tag, row, x, y, ..] = match p.validate_semantics() {
        Ok(()) => [0, u32::MAX.into(), 0, 0, 0, 0, 0, 0],
        Err(error) => {
            let (mut words, [table, field, _]) = project_error(&error);
            match error {
                PlanError::BadReference { .. } => {
                    let (id, f): (u64, u64) = match (table, field) {
                        ("list_maxima", "count") => (table_id::LIST_MAXIMA.into(), 1),
                        ("resource_pages", "args") => (table_id::RESOURCE_PAGES.into(), 5),
                        ("resource_pages", "gate") => (table_id::RESOURCE_PAGES.into(), 6),
                        ("header", "router") => (u32::MAX.into(), 1),
                        ("header", "locale") => (u32::MAX.into(), 2),
                        ("header", "format") => (u32::MAX.into(), 3),
                        _ => include!("fields.rs"),
                    };
                    detail = format!(" and dst[0]=={id} and dst[2]=={f}");
                }
                PlanError::DuplicateFace { .. } => detail = format!(" and dst[2]=={}", words[4]),
                PlanError::WrongEntry | PlanError::GenericStacks | PlanError::TooManyStacks(_) => {
                    words[1] = u32::MAX.into()
                }
                PlanError::SiteTooDeep { .. } => {
                    detail = format!(
                        " and dst[0]=={}",
                        if table == "nodes" {
                            table_id::NODES
                        } else {
                            table_id::REGIONS
                        }
                    )
                }
                _ => {}
            }
            words
        }
    };
    let mut text = Vec::new();
    for id in [
        p.router.map(|v| v.0),
        p.locale.map(|v| v.0),
        p.format.map(|v| v.0),
        p.snapshot_refresh.map(|v| v.0),
    ] {
        text.extend(id.unwrap_or(u32::MAX).to_le_bytes());
    }
    for s in core::iter::once(p.snapshot_entry.as_str()).chain(p.strings.iter()) {
        text.extend((u32::try_from(s.len()).unwrap()).to_le_bytes());
        text.extend(s.as_bytes());
    }
    let mut body = String::new();
    let owners: Vec<_> = p
        .slots
        .iter()
        .map(|s| s.owner.map_or(u32::MAX, |i| i.0))
        .collect();
    let resources: Vec<_> = p
        .resources
        .iter()
        .flat_map(|r| [r.ty.0, r.args.start, r.args.len, r.gate.start, r.gate.len])
        .collect();
    let args: Vec<_> = p
        .args
        .iter()
        .flat_map(|a| [a.expr.offset, a.expr.len])
        .collect();
    for (name, v) in [("o", &owners), ("r", &resources), ("a", &args)] {
        body += &format!(
            "\tvar {name}: FixedArray[u32,{}]=fixed_new()\n",
            v.len().max(1)
        );
        for (i, x) in v.iter().enumerate() {
            body += &format!("\t{name}[{i}]={x}\n");
        }
    }
    let (no, nr, na) = (owners.len(), resources.len(), args.len());
    let mut derives = Vec::new();
    for r in &p.derives {
        derives.extend([
            r.body.offset,
            r.body.len,
            r.owner.map_or(u32::MAX, |i| i.0),
            r.unsettled as u32,
            r.ty.0,
        ]);
    }
    body += &format!(
        "\tvar d: FixedArray[u32,{}]=fixed_new()\n",
        derives.len().max(1)
    );
    for (i, v) in derives.iter().enumerate() {
        body += &format!("\td[{i}]={v}\n");
    }
    let n = derives.len();
    let data = literal(&sem_rows(p));
    let text = literal(&text);
    let code = literal(&p.code);
    let bytes = literal(&p.data);
    println!("---\n{body}\tvar dst: FixedArray[u64,5]=fixed_new()\n\tlet tag=plan_semantics_call(data: {data}, text: {text}, bytes: {bytes}, code: {code}, derives: d.as_slice().take({n}), owners: o.as_slice().take({no}), resources: r.as_slice().take({nr}), args: a.as_slice().take({na}), op: {op}, id: 0, length: 0, edit dst: dst.as_mut_slice())\n\treturn tag=={tag} and dst[1]=={row} and dst[3]=={x} and dst[4]=={y}{detail}");
}
fn pagination_cases(page: &ResourcePagesRow) {
    // The public lookup accepts unvalidated tables. Distinguish equal keys by row.
    for keys in [
        &[0, 0, 0, 9, 1][..], &[], &[1], &[0, 1], &[1, 1, 1],
        &[0, 1, 1, 2], &[1, 0, 1, 9, 0, 1], &[0, 1, u32::MAX],
    ] {
        let mut p = PlanBuilder::new(0, 0).finish().unwrap();
        for (i, &key) in keys.iter().enumerate() {
            let mut row = page.clone();
            row.resource = ResourcesId(key);
            row.max_pages = 100 + i as u32;
            p.resource_pages.push(row);
        }
        let data = literal(&sem_rows(&p));
        for id in [1, 0, 2, 9, u32::MAX] {
            let answer = p.pagination(ResourcesId(id)).map_or(u32::MAX, |r| r.max_pages - 100);
            println!("---\n\tvar dst: FixedArray[u64,5]=fixed_new()\n\tvar empty: FixedArray[u32,1]=fixed_new()\n\tlet z=empty.as_slice().take(0)\n\treturn plan_semantics_call(data: {data}, text: b\"\", bytes: b\"\", code: b\"\", derives: z, owners: z, resources: z, args: z, op: 3, id: {id}, length: 0, edit dst: dst.as_mut_slice())=={answer}");
        }
    }
}

fn first_region_cycle() {
    let mut p = PlanBuilder::new(0, 0).finish().unwrap();
    p.arms.push(ArmsRow { region: RegionsId(0) });
    p.regions.push(RegionsRow {
        kind: RegionKind::Each,
        parent: None,
        arm: Some(ArmsId(0)),
        order: 0,
        subject: Code { offset: 0, len: 0 },
        key: Code { offset: 0, len: 0 },
        arms: ArmsRange { start: 0, len: 1 },
    });
    assert!(matches!(p.validate_semantics(), Err(PlanError::SiteTooDeep { table: "regions", row: 0 })));
    vector(&p);
    // Shift the same region past node zero and distinguish both arm errors.
    let mut b = PlanBuilder::new(0, 0);
    let root = b.node(0, None, None, 0, &[], &[], None);
    p.nodes = b.plan().nodes.clone();
    vector(&p);
    p.regions[0].parent = Some(root);
    vector(&p);
    p.regions[0].arm = None;
    vector(&p);
}

fn main() {
    first_region_cycle();
    include!("settled_case.rs");
    include!("pages.rs");
    boundaries();
    topology_cases();
    let mut p = sample();
    vector(&p);
    for (wait, maximum, frame, tolerance) in include!("waits.rs") {
        let mut q = p.clone();
        let r = &mut q.timers[0];
        r.wait = wait;
        r.max_ms = maximum;
        r.frame = frame;
        r.tolerance_ms = tolerance;
        if frame {
            r.interval_ms = 0;
            r.once = false;
        }
        vector(&q);
    }
    p.timers[0].interval_ms = 0;
    vector(&p);
    p.timers[0].once = true;
    vector(&p);
    p.timers[0].frame = true;
    vector(&p);
    p.timers[0].once = false;
    vector(&p);
    p.regions[0].arms.len = 0;
    vector(&p);
    let mut p = sample();
    p.nodes.to_mut()[0].parent = Some(NodesId(1));
    vector(&p);
    let mut p = sample();
    p.types[0].elem = Some(TypesId(0));
    vector(&p);
    let mut p = sample();
    p.resources[0].context = 2;
    vector(&p);
    let mut p = sample();
    p.resources[0].initial_args.len = 0;
    vector(&p);
    let mut p = sample();
    p.snapshot_entry = "entry".into();
    vector(&p);
    let mut p = sample();
    p.list_maxima = vec![ListMaximaRow { maximum: 0 }; p.types.len()];
    vector(&p);
    p.list_maxima[0].maximum = 2;
    vector(&p);
}

fn boundaries() {
    let mut p = sample();
    p.snapshot_entry = "entry".into();
    p.snapshot_refresh = Some(SourcesId(0));
    vector(&p);
    let mut b = PlanBuilder::new(0, 0);
    let state = b.record("State", &[]);
    let unit = b.constant(&Value::Unit);
    b.slot("snapshot_state", state, unit);
    let root = b.node(0, None, None, 0, &[], &[], None);
    let mut slots = Vec::new();
    for name in ACTIVITY_PLACEMENTS {
        let root = b.node(1, Some(root), None, 0, &[], &[], None);
        slots.push(ActivitySlotsRow {
            name: b.str(name),
            root,
        });
    }
    let mut p = b.plan().clone();
    p.snapshot_entry = "entry".into();
    p.activity_slots = slots;
    vector(&p);
    p.slots[0].owner = Some(ArmsId(0));
    vector(&p);
    p.slots[0].owner = None;
    p.slots[0].name = p.activity_slots[0].name;
    vector(&p);
    p.activity_slots[0].root = root;
    vector(&p);
    b.node(1, Some(root), None, 0, &[], &[], None);
    p.nodes = b.plan().nodes.clone();
    p.activity_slots[0].root = NodesId(1);
    vector(&p);
    let mut b = PlanBuilder::new(0, 0);
    let parent = b.route("home", "/", None, false, true);
    let child = b.route("child", "/x", Some(parent), false, false);
    b.route_inspector(child);
    let static_name = b.str(STATIC_PAGES);
    let mut p = b.plan().clone();
    p.routes[1].presentation = RoutePresentation::Sheet;
    vector(&p);
    p.route_inspectors[0].route = RoutesId(2);
    vector(&p);
    p.route_inspectors[0].route = parent;
    vector(&p);
    p.route_inspectors[0].route = child;
    p.route_inspectors.push(p.route_inspectors[0].clone());
    vector(&p);
    p.route_inspectors.clear();
    p.routes[1].notfound = true;
    vector(&p);
    p.routes[1].notfound = false;
    p.routes[0].pages = static_name;
    for item in [Value::str("x"), Value::Unit] {
        let raw = Value::list(vec![item]).to_bytes();
        p.routes[0].pages_args = Bytes {
            offset: 0,
            len: u32::try_from(raw.len()).unwrap(),
        };
        p.data = raw.into();
        vector(&p);
    }
    let mut p = sample();
    p.slots[0].late = true;
    vector(&p);
    p.slots[0].owner = Some(ArmsId(0));
    p.slots[0].persist = true;
    vector(&p);
    p.slots[0].late = false;
    vector(&p);
    p.slots[0].owner = None;
    vector(&p);
    p.router = Some(SlotsId(0));
    vector(&p);
    let mut p = sample();
    p.resources[0].context = 1;
    vector(&p);
    p.resources[0].each = ArgsRange { start: 0, len: 1 };
    vector(&p);
    p.resources[0].context = 0;
    p.resources[0].initial = Bytes::default();
    p.resources[0].initial_args = Bytes::default();
    vector(&p);
    p.resources[0].each.len = 2;
    vector(&p);
    let saved = p.clone();
    p.resources[0].context = 1;
    vector(&p);
    let mut p = saved.clone();
    p.types[p.resources[0].ty.0 as usize].elem = None;
    vector(&p);
    let mut p = saved.clone();
    p.types[p.resources[0].ty.0 as usize].kind = TypeKind::Option;
    vector(&p);
    let mut p = saved.clone();
    let mut target = p.resources[0].clone();
    target.each.len = 0;
    p.resources.push(target);
    p.resources[0].placeholder = Some(ResourcesId(1));
    vector(&p);
    let mut p = sample();
    p.resources[0].each.len = 2;
    vector(&p);
    p.resources[0].placeholder = Some(ResourcesId(0));
    vector(&p);
    for names in [["", ""], ["a", "b"], ["a", "a"], ["", "a"]] {
        let mut b = PlanBuilder::new(0, 0);
        let u = b.constant(&Value::Unit);
        b.surface("s", &[(names[0], u), (names[1], u)]);
        let mut p = b.plan().clone();
        vector(&p);
        p.surfaces[0].mode = SurfaceArgsMode::Named;
        vector(&p);
    }
    let mut b = PlanBuilder::new(0, 0);
    let source = b.str("test.ttf");
    let mut p = b.plan().clone();
    p.faces.push(FacesRow {
        source,
        weight: 1,
        weight_max: 1000,
        stretch_min: 1,
        stretch_max: 1,
        italic: false,
    });
    p.faces.push(p.faces[0].clone());
    p.families.push(FamiliesRow {
        name: source,
        faces: FacesRange { start: 0, len: 2 },
    });
    vector(&p);
    p.faces[0].stretch_max=100;
    for maximum in [99,100,101,125] {
        p.faces[1].stretch_max=maximum;
        vector(&p);
    }
    p.faces[1].stretch_max=100;
    p.faces[1].italic = true;
    vector(&p);
    p.faces[1].weight = 0;
    vector(&p);
    p.faces[1].weight = 1000;
    p.faces[1].stretch_min = 0;
    vector(&p);
    let mut p = sample();
    let mut stack=p.clone();
    stack.stack_members.resize(65,stack.stack_members[0].clone());
    for count in [0,1,63,64,65] {
        stack.stacks[0].members.len=count;
        vector(&stack);
    }
    for wait in 0..=5 {
        for maximum in [0,50] {
            let mut timer=p.clone();
            let t=&mut timer.timers[0];
            t.wait=wait;
            t.interval_ms=100;
            t.max_ms=maximum;
            vector(&timer);
        }
    }
    p.stacks.truncate(7);
    p.stack_members.rotate_right(1);
    for stack in &mut p.stacks {
        stack.members.start += 1;
    }
    vector(&p);
    let mut p = sample();
    p.stack_members[0].kind = StackMemberKind::Serif;
    vector(&p);
    p.stacks[0].members.len = 65;
    vector(&p);
    let mut p = sample();
    for (node, state) in [(0, 1), (0, 2), (1, 1), (1, 1)] {
        p.looks.push(LooksRow {
            node: NodesId(node),
            state,
            bindings: BindingsRange { start: 0, len: 0 },
        });
        vector(&p);
    }
    p.looks[3].state = 3;
    vector(&p);
}

fn topology_cases() {
    let mut p = sample();
    p.nodes.to_mut()[1].arm = Some(ArmsId(0));
    vector(&p);
    let mut p = sample();
    p.types[0].elem = Some(TypesId(1));
    p.types[1].elem = Some(TypesId(0));
    vector(&p);
    let mut b = PlanBuilder::new(0, 0);
    let mut parent = None;
    for i in 1..=257 {
        parent = Some(b.node(0, parent, None, 0, &[], &[], None));
        if i >= 256 {
            vector(b.plan());
        }
    }
    let mut b = PlanBuilder::new(0, 0);
    let number = b.primitive(TypeKind::Number);
    let optional = b.option(number);
    let unit = b.constant(&Value::Unit);
    let slot = b.slot("target", optional, unit);
    b.mutation("set", slot, number);
    let mut p = b.plan().clone();
    vector(&p);
    p.mutations.push(p.mutations[0].clone());
    p.mutations[1].ty = optional;
    vector(&p);
    p.mutations.pop();
    p.mutations[0].ty = optional;
    vector(&p);
    p.slots[0].owner = Some(ArmsId(0));
    vector(&p);
    p.slots[0].owner = None;
    p.slots[0].ty = number;
    vector(&p);
    let mut p = sample();
    p.timers[0].change = true;
    p.timers[0].interval_ms = 0;
    p.timers[0].once = true;
    vector(&p);
    p.timers[0].keyed = true;
    vector(&p);
    p.timers[0].wait = 1;
    vector(&p);
    p.timers[0].wait = 0;
    p.timers[0].max_ms = 1;
    vector(&p);
    p.timers[0].max_ms = 0;
    p.timers[0].frame = true;
    vector(&p);
    p.timers[0].frame = false;
    p.timers[0].interval_ms = 1;
    vector(&p);
    p.timers[0].interval_ms = 0;
    p.timers[0].once = false;
    vector(&p);
    p.timers[0].once = true;
    p.timers[0].tolerance_ms = 1;
    vector(&p);
}

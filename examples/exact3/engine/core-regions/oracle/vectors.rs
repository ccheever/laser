use exact_core_regions::template::{address, occurrences};

fn lit(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for b in bytes {
        s.push_str(&format!("\\x{b:02x}"));
    }
    s.push('"');
    s
}

fn path_case(path: &str, key: &str) {
    let answer = address(path, key);
    let (path, key, want) = (
        lit(path.as_bytes()),
        lit(key.as_bytes()),
        lit(answer.as_bytes()),
    );
    println!("\tif not cr_check_address(path: {path}, key: {key}, want: {want}): return false");
    parse_case(&answer);
}

fn parse_case(s: &str) {
    let mut at = 0;
    for key in occurrences(s) {
        let start = key.as_ptr() as usize - s.as_ptr() as usize;
        let end = start + key.len();
        let span = ((start as u64) << 32) | end as u64;
        println!(
            "\tif cr_next(data: {}, start: {at})!={span}: return false",
            lit(s.as_bytes())
        );
        at = end;
    }
    println!(
        "\tif cr_next(data: {}, start: {at})!=0: return false",
        lit(s.as_bytes())
    );
}

fn main() {
    scheduling();
    memo_cases();
    gate_state();
    decision_cases();
    member_cases();
    descending();
    audit_edges();
    leaf_descent();
    delivered();
    components();
    events();
    keys();
    gates();
    topology();
    landings();
    named();
    println!("pub fn test_cr_template() -> bool:");
    for (path, key) in [
        ("", ""),
        ("/0", "n:1"),
        ("/0:3:n:7/1", "s:a key of more than nine bytes"),
        ("/1:0:/99", "s:海/🌲:"),
    ] {
        path_case(path, key);
    }
    for n in [0, 9, 10, 99, 100, 12_345, usize::MAX] {
        println!("\tif not cr_check_digits(n: {n}, want: b\"{n}\"): return false");
    }
    for s in [
        "/",
        "/:1:x",
        ":+1:z",
        ":01:z",
        ":1:é",
        ":33:",
        ":4294967296:x",
        ":1:a/:2:bc",
        ":0::0:",
    ] {
        parse_case(s);
    }
    let mut x = 817_u32;
    for _ in 0..16 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        path_case(&format!("/{x}"), &"x".repeat((x % 31) as usize));
    }
    println!("\treturn true");
    end_edits();
}

use exact_core_regions::template::delivered::{own, resource};
use exact_plan::{Opcode, Operand, Stdlib};
include!("harvest/body.rs");

fn wire(code: &[u8]) {
    let src = lit(code);
    let value = resource(code).map_or(0, |n| n as u64 + 1);
    println!(
        "\tif cr_own(body: {src}, index: true)!={}: return false",
        own(code)
    );
    println!("\tif cr_resource({src})!={value}: return false");
}

fn delivered() {
    println!("pub fn test_cr_opcodes() -> bool:");
    for op in Opcode::ALL {
        if op != Opcode::Call {
            wire(&body(op, 0));
        }
    }
    wire(&[Opcode::LoadItem as u8]);
    for op in [Opcode::LoadItem, Opcode::LoadIndex] {
        let mut outer = body(op, 0);
        outer[1] = 1;
        wire(&outer);
    }
    println!("\treturn true\npub fn test_cr_roster() -> bool:");
    for id in 0..Stdlib::ALL.len() {
        wire(&body(Opcode::Call, id as u8));
    }
    for id in [0, 1, 0x8000007f, u32::MAX] {
        let mut buf = body(Opcode::LoadResource, 0);
        buf[1..5].copy_from_slice(&id.to_le_bytes());
        for i in 0..=buf.len() {
            wire(&buf[..i]);
        }
    }
    println!("\treturn true\npub fn test_cr_random() -> bool:");
    let mut x = 782_u64;
    for i in 0..64 {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut buf = body(Opcode::Call, x as u8);
        buf.extend_from_slice(&x.to_le_bytes()[..i % 9]);
        wire(&buf);
    }
    println!("\treturn true");
}

include!("harvest/projection.rs");

fn array(name: &str, xs: &[u32]) -> String {
    println!(
        "\tvar {name}: FixedArray[u32, {}]=fixed_new()",
        xs.len().max(1)
    );
    for (j, x) in xs.iter().enumerate() {
        if *x != 0 {
            println!("\t{name}[{j}]={x}");
        }
    }
    println!("\tlet {name}_all={name}.as_slice()");
    println!("\tlet {name}_view={name}_all.take({})", xs.len());
    format!("{name}_view")
}

fn components() {
    use exact_core_regions::template::{component_fills, component_scopes};
    use exact_plan::*;
    for n in 0..8 {
        let mut p = Plan::default();
        for i in 0..6 {
            p.regions.push(RegionsRow {
                parent: None,
                arm: if i == 5 { Some(ArmsId(4)) } else { None },
                order: i,
                kind: RegionKind::When,
                subject: Code::default(),
                key: Code::default(),
                arms: ArmsRange { start: i, len: 1 },
            });
            p.arms.push(ArmsRow {
                region: RegionsId(i),
            });
        }
        for i in 0..3 {
            p.component_defs.push(ComponentDefsRow {
                name: StrId(i),
                arm: ArmsId(i),
                props: Default::default(),
            });
            p.component_uses.push(ComponentUsesRow {
                def: ComponentDefsId(i),
                parent: None,
                arm: i.checked_sub(1).map(ArmsId),
                order: i,
                args: Default::default(),
            });
        }
        p.component_def_frames.push(ComponentDefFramesRow {
            def: ComponentDefsId(2),
            slots: Default::default(),
            action_props: Default::default(),
        });
        for (id, fill) in [(0, 3), (1, 4), (1, 3)] {
            p.component_use_frames.push(ComponentUseFramesRow {
                use_id: ComponentUsesId(id),
                action_args: Default::default(),
                slot_arm: Some(ArmsId(fill)),
            });
        }
        for (bit, def, arm) in [(1, 0, 5), (2, 1, 1), (4, 0, 0)] {
            if n & bit != 0 {
                p.component_slots.push(ComponentSlotsRow {
                    def: ComponentDefsId(def),
                    arm: Some(ArmsId(arm)),
                    parent: None,
                    order: 0,
                });
            }
        }
        println!("pub fn test_cr_scopes_{n}() -> bool:");
        for (i, table) in cr_tables(&p).iter().enumerate() {
            array(&format!("c{i}"), table);
        }
        println!("\tvar rows: FixedArray[u32, 3]=fixed_new()\n\tvar work: FixedArray[u32, 15]=fixed_new()");
        println!("\tif not cr_component_scopes(defs: c0_view, parents: c1_view, uses: c2_view, frames: c3_view, captured: c4_view, slots: c5_view, edit rows: rows.as_mut_slice(), edit work: work.as_mut_slice()): return false");
        for (i, s) in component_scopes(&p).iter().enumerate() {
            let tag = s.slot_arm.map_or(u32::from(s.captured), |a| a.0 + 2);
            println!("\tif rows[{i}]!={tag}: return false");
        }
        let mut at = 0;
        for (u, a) in component_fills(&p) {
            let pair = (u.order as u64) << 32 | (a.0 as u64 + 2);
            println!(
                "\tif cr_component_fills(rows: rows.as_slice(), start: {at})!={pair}: return false"
            );
            at = u.order + 1;
        }
        println!("\treturn cr_component_fills(rows: rows.as_slice(), start: {at})==0");
    }
}
struct Scope;
impl exact_core_eval::Scope for Scope {
    fn slot(
        &mut self,
        _: exact_plan::SlotsId,
        pc: usize,
    ) -> Result<exact_plan::Value, exact_core_eval::Trap> {
        Err(exact_core_eval::Trap::Malformed { pc })
    }
    fn executable(&self, _: u32) -> Option<std::rc::Rc<[exact_core_eval::Step]>> {
        None
    }
    fn cut(&self, _: Option<u32>) -> Option<u16> {
        None
    }
}

fn events() {
    use exact_core::SlotId;
    use exact_core_regions::mounted::{EventError, Sites};
    use exact_plan::*;
    let mut p = Plan::default();
    let mut sites = Sites::default();
    let kinds = [
        EventKind::Press,
        EventKind::Navigate,
        EventKind::Drop,
        EventKind::Dragenter,
        EventKind::Dragover,
        EventKind::Dragleave,
        EventKind::Keyboardgeometrychange,
        EventKind::Press,
    ];
    p.nodes.to_mut().push(NodesRow {
        node_type: 0,
        arm: None,
        parent: None,
        order: 0,
        bindings: Default::default(),
        handlers: HandlersRange {
            start: 0,
            len: u32::try_from(kinds.len()).unwrap(),
        },
        surface: None,
    });
    for (i, event) in kinds.into_iter().enumerate() {
        p.handlers.push(HandlersRow {
            event,
            action: ActionsId(u32::try_from(i).unwrap()),
            args: Default::default(),
        });
        p.actions.push(ActionsRow {
            name: StrId(0),
            params: Default::default(),
            writes: Default::default(),
            body: Default::default(),
        });
    }
    let events = lit(&kinds.map(|k| k as u8));
    let id = SlotId::initial(7);
    println!("pub fn test_cr_events() -> bool:");
    for target in [None, Some(NodesId(0)), Some(NodesId(4))] {
        for kind in [EventKind::Press, EventKind::Drop, EventKind::Change] {
            let tag = match sites.handler(&p, id, target, kind) {
                Ok(h) => 2 + h.action.0,
                Err(EventError::UnknownTarget(_)) => 0,
                Err(EventError::MissingHandler(_)) => 1,
                _ => unreachable!(),
            };
            let row = target.map_or(u32::MAX, |t| t.0);
            println!("\tif cr_handler(row: {row}, nodes: 1, first: 0, kind: {}, events: {events})!={tag}: return false",kind as u32);
        }
    }
    println!("\tvar rows: FixedArray[u64, 15]=fixed_new()");
    let mut count = 0;
    for (slot, s) in [
        (10, ""),
        (1, "ordinary"),
        (7, "CHECKBOX"),
        (7, "rADio"),
        (7, "File"),
        (7, "date"),
        (7, "time"),
        (7, "DaTetime-local"),
        (7, "daté"),
        (7, "radio "),
    ] {
        let target = SlotId::initial(slot);
        let text = lit(s.as_bytes());
        let control = StrId(u32::try_from(p.strings.len()).unwrap());
        p.strings.push(s);
        sites.mount(&p, target, NodesId(0), Some(control)).unwrap();
        let result = sites.invocation(
            &p,
            target,
            None,
            EventKind::Press,
            Some(Value::Bool(true)),
            &mut Scope,
            None,
        );
        let rejected = matches!(result, Err(EventError::ControlPayload(_)));
        let code = if rejected { control.0 } else { u32::MAX };
        let tag = if rejected { 2 } else { 4 };
        let prev = count;
        count = if count == 0 { 3 } else { (count + 6).min(15) };
        println!("\tif cr_sites_mount(edit rows: rows.as_mut_slice(), count: {prev}, slot: {slot}, gen: 0, node: 0, control: {}, text: {text})!={count}: return false",control.0);
        let node = sites.node(target).unwrap().0;
        println!("\tif not cr_check_site(rows: rows.as_slice(), count: {count}, slot: {slot}, want: {}): return false",((code as u64)<<32)|node as u64);
        println!("\tif cr_invocation(kind: 0, cursor: 0, args: 0, takes: 0, payload: true, control: {rejected}, named: false, evaluator: false)!={tag}: return false");
    }
    for kind in kinds {
        for takes in 0..2 {
            for a in &mut p.actions {
                a.params.len = takes;
            }
            let (_, params) = sites
                .invocation(
                    &p,
                    id,
                    None,
                    kind,
                    Some(Value::Bool(true)),
                    &mut Scope,
                    Some(|_, _, _| unreachable!()),
                )
                .unwrap();
            println!("\tif cr_invocation(kind: {}, cursor: 0, args: 0, takes: {takes}, payload: true, control: false, named: false, evaluator: true)!={}: return false",kind as u32,params.len());
        }
    }
    println!("\treturn true");
}

struct Subject(exact_plan::Value);
impl exact_core_eval::Scope for Subject {
    fn slot(
        &mut self,
        _: exact_plan::SlotsId,
        _: usize,
    ) -> Result<exact_plan::Value, exact_core_eval::Trap> {
        Ok(self.0.clone())
    }
    fn index(&self, depth: u16, _: usize) -> Result<exact_plan::Value, exact_core_eval::Trap> {
        assert_eq!(depth, 0);
        Ok(exact_plan::Value::Number(42.0))
    }
    fn executable(&self, _: u32) -> Option<std::rc::Rc<[exact_core_eval::Step]>> {
        None
    }
    fn cut(&self, _: Option<u32>) -> Option<u16> {
        None
    }
}

fn simple_plan() -> exact_plan::Plan {
    use exact_plan::*;
    let mut p = Plan::default();
    p.slots.push(SlotsRow {
        name: StrId(0),
        ty: TypesId(0),
        init: Code::default(),
        owner: None,
        late: false,
        persist: false,
    });
    p.code = vec![
        Opcode::LoadSlot as u8,
        0,
        0,
        0,
        0,
        Opcode::Return as u8,
        Opcode::LoadItem as u8,
        0,
        0,
        Opcode::Return as u8,
    ]
    .into();
    p.nodes.to_mut().push(NodesRow {
        node_type: 0,
        arm: None,
        parent: None,
        order: 0,
        bindings: Default::default(),
        handlers: Default::default(),
        surface: None,
    });
    p.regions.push(RegionsRow {
        parent: Some(NodesId(0)),
        arm: None,
        order: 1,
        kind: RegionKind::Each,
        subject: Code { offset: 0, len: 6 },
        key: Code { offset: 6, len: 4 },
        arms: ArmsRange { start: 0, len: 1 },
    });
    p.arms.push(ArmsRow {
        region: RegionsId(0),
    });
    p
}

fn forest(p: &exact_plan::Plan) -> exact_core_regions::template::Forest {
    use exact_core_regions::template::*;
    Template::declared(
        p,
        component_scopes(p),
        |_| Some(exact_core::layout_seam::LayoutKind::Container),
        |_| Ok(None),
    )
    .unwrap()
    .lower_forest(p, exact_core_eval::lower)
    .unwrap()
}

fn keys() {
    use exact_core_regions::template::Fresh;
    use exact_plan::Value;
    use exact_plan::Value::*;
    let p = simple_plan();
    let forest = forest(&p);
    // A key may read the enclosing index, but then it is not its item's own.
    for depth in [0u8, 1] {
        let mut outer = simple_plan();
        let mut code = outer.code.to_vec();
        code[6] = exact_plan::Opcode::LoadIndex as u8;
        code[7] = depth;
        outer.code = code.into();
        let got = self::forest(&outer).occurrences(
            0, &outer, &mut Subject(Value::list(vec![Bool(true)])), &Fresh,
        ).unwrap();
        assert_eq!(got.keyed.len(), 1);
        assert_eq!(got.keyed[0].1.own, depth == 0);
        assert_eq!(got.keyed[0].1.identity, if depth == 0 { "n:0" } else { "n:42" });
    }
    let mut items = vec![
        Bool(false),
        Bool(true),
        Number(-0.),
        Number(0.),
        Value::str("0"),
        Value::str("海"),
        Bool(true),
        Number(1.25),
        Number(-1.25),
        Number(1.25),
        Value::str("海"),
        Bool(true),
        Value::str(""),
        Value::str("d2:s:x"),
        Number(f64::MIN_POSITIVE),
        Number(f64::MAX),
        Number(f64::from_bits(1)),
    ];
    items.extend((0..12).map(|_| Value::str("dup")));
    let result = forest
        .occurrences(0, &p, &mut Subject(Value::list(items)), &Fresh)
        .unwrap();
    println!("pub fn test_cr_keys() -> bool:\n\tvar slots: FixedArray[u64, 112]=fixed_new()");
    let mut pool = String::new();
    for (_, k) in result.keyed {
        let (tag, bits) = match &k.key {
            Number(x) => (0, x.to_bits()),
            Bool(b) => (1, *b as u64),
            _ => (2, 0),
        };
        let text = lit(k.key.text().as_bytes());
        let plain = k
            .identity
            .strip_prefix('d')
            .map(|s| s.split_once(':').unwrap().1)
            .unwrap_or(&k.identity);
        let at = pool.len();
        pool.push_str(plain);
        println!("\tif not cr_key_case(tag: {tag}, bits: {bits}, text: {text}, plain: {}, pool: {}, at: {at}, want: {}, edit slots: slots.as_mut_slice()): return false",
            lit(plain.as_bytes()),lit(pool.as_bytes()),lit(k.identity.as_bytes()));
    }
    for (v, tag, bits) in [
        (Unit, 3, 0),
        (Number(f64::INFINITY), 0, f64::INFINITY.to_bits()),
        (Number(f64::NEG_INFINITY), 0, f64::NEG_INFINITY.to_bits()),
        (Number(f64::NAN), 0, f64::NAN.to_bits()),
    ] {
        let err = forest
            .occurrences(0, &p, &mut Subject(Value::list(vec![v])), &Fresh)
            .err()
            .unwrap();
        let printed = format!("{err:?}");
        let expected = if printed.contains("NonFiniteKey") {
            -2
        } else {
            assert!(printed.contains("TypeMismatch"));
            -1
        };
        println!(
            "\tif not cr_bad_key(tag: {tag}, bits: {bits}, expected: {expected}): return false"
        );
    }
    for spent in [
        0,
        1,
        exact_plan::strings::MAX_STRING - 24,
        exact_plan::strings::MAX_STRING - 23,
    ] {
        let v = forest.appended(0, &p, &mut Scope, &Fresh, 0, spent, &[Bool(true)]);
        println!(
            "\tif cr_refused(cr_charge(spent: {spent}, bytes: 24))!={}: return false",
            v.is_err()
        );
    }
    println!("\treturn true");
}

struct Gate {
    stands: [u8; 5],
    seen: Vec<u8>,
}
impl exact_core_regions::template::gated::Gate for Gate {
    fn holds(
        &mut self,
        id: u32,
        _: &str,
        _: &exact_core::keyed::instances::Instances<exact_plan::Value>,
        _: &exact_core::keyed::instances::LocalWrites<exact_plan::Value>,
        _: &mut exact_core::keyed::instances::Instances<exact_plan::Value>,
    ) -> exact_core_regions::template::gated::Stand {
        use exact_core_regions::template::gated::Stand::*;
        self.seen.push((id - 1) as u8);
        match self.stands[(id - 1) as usize] {
            0 => Free,
            1 => Open,
            _ => Held,
        }
    }
}

fn gates() {
    use exact_core_regions::template::gated;
    use exact_plan::*;
    let mut p = simple_plan();
    for (i, parent) in [None, Some(1), Some(2), Some(1), None]
        .into_iter()
        .enumerate()
    {
        p.nodes.to_mut().push(NodesRow {
            node_type: 0,
            arm: Some(ArmsId(0)),
            parent: parent.map(NodesId),
            order: u32::try_from(i).unwrap(),
            bindings: Default::default(),
            handlers: Default::default(),
            surface: None,
        });
    }
    let f = forest(&p);
    // Render the same tree without a gate. The ordinary append cursor
    // has its own ABI entry, and must complete both siblings after a pop.
    let (plain, _) = f.render(
        &p,
        &mut Subject(Value::list(vec![Value::Bool(true)])),
        &Default::default(),
        &Default::default(),
        &mut None,
    ).unwrap();
    assert_eq!(plain.len(), 2);
    let children = &plain[0].children;
    assert_eq!(children.len(), 2);
    assert_eq!(children[0].children.len(), 1);
    assert!(children[0].children[0].children.is_empty());
    assert!(children[1].children.is_empty() && plain[1].children.is_empty());
    assert_eq!(children[1].row.key, format!("{}/1", plain[0].row.key));
    assert_eq!(children[0].children[0].row.key, format!("{}/0/0", plain[0].row.key));
    println!("pub fn test_cr_gates() -> bool:");
    for n in 0..27 {
        let stands = [n % 3, n / 3 % 3, n / 9, 1, 0];
        let mut gate = Gate {
            stands,
            seen: vec![],
        };
        let (nodes, _) = gated::render(
            &f,
            &p,
            &mut Subject(Value::list(vec![Value::Bool(true)])),
            &Default::default(),
            &Default::default(),
            &mut gate,
            &mut None,
        )
        .unwrap();
        assert_eq!(nodes.len(), 2);
        println!(
            "\tif not cr_check_walk(stands: {}, want: {}): return false",
            lit(&stands),
            lit(&gate.seen)
        );
    }
    for matching in [false, true] {
        p.regions[0].kind = if matching {
            RegionKind::Match
        } else {
            RegionKind::When
        };
        p.regions[0].arms.len = 2;
        if p.arms.len() == 1 {
            p.arms.push(ArmsRow {
                region: RegionsId(0),
            });
        }
        let f = forest(&p);
        for (tag, present, value) in [
            (0, true, Value::Bool(true)),
            (0, false, Value::Bool(false)),
            (1, false, Value::Option(None)),
            (1, true, Value::Option(Some(std::rc::Rc::new(Value::Unit)))),
            (2, false, Value::Unit),
        ] {
            let mut gate = Gate {
                stands: [0; 5],
                seen: vec![],
            };
            let outcome = gated::render(
                &f,
                &p,
                &mut Subject(value),
                &Default::default(),
                &Default::default(),
                &mut gate,
                &mut None,
            );
            let answer = match outcome {
                Ok((v, _)) => usize::from(v.is_empty()),
                Err(e) => {
                    assert!(format!("{e:?}").contains("TypeMismatch"));
                    2
                }
            };
            println!("\tif cr_branch(matching: {matching}, tag: {tag}, present: {present})!={answer}: return false");
        }
    }
    println!("\treturn true");
}

include!("harvest/plan.rs");
include!("harvest/predicates.rs");
fn topology() {
    use exact_core_regions::template::{interval, layout_parent};
    use exact_plan::*;
    let mut p = simple_plan();
    for (parent, arm, order) in [(Some(0), None, 4), (Some(0), None, 9), (None, Some(0), 0)] {
        p.nodes.to_mut().push(NodesRow {
            node_type: 0,
            arm: arm.map(ArmsId),
            parent: parent.map(NodesId),
            order,
            bindings: Default::default(),
            handlers: Default::default(),
            surface: None,
        });
    }
    for case in 0..5 {
        if case == 1 {
            p.regions[0].parent = Some(NodesId(1));
        }
        if case == 2 {
            let mut row = p.region(RegionsId(0)).clone();
            row.parent = Some(NodesId(2));
            row.arms.start = 1;
            p.regions.push(row);
            p.arms.push(ArmsRow {
                region: RegionsId(1),
            });
        }
        if case == 3 {
            p.component_defs.push(ComponentDefsRow {
                name: StrId(0),
                arm: ArmsId(0),
                props: Default::default(),
            });
            p.component_uses.push(ComponentUsesRow {
                def: ComponentDefsId(0),
                parent: Some(NodesId(0)),
                arm: None,
                order: 6,
                args: Default::default(),
            });
        }
        if case == 4 {
            p.component_uses.clear();
            p.regions[1].parent = None;
        }
        println!("pub fn test_cr_topo_{case}() -> bool:");
        for (j, t) in cr_places(&p).iter().enumerate() {
            array(&format!("q{j}"), t);
        }
        println!("\tvar work: FixedArray[u32, 12]=fixed_new()\n\tvar span: FixedArray[u32, 3]=fixed_new()");
        let span = interval(&p);
        println!("\tif cr_interval(nodes: q0_view, arms: q1_view, carriers: q2_view, regions: q3_view, uses: q4_view, edit work: work.as_mut_slice(), edit span: span.as_mut_slice())!={}: return false",span.is_some());
        if let Some(s) = span {
            let last = (0..=10)
                .filter(|&i| s.contains(Some(s.parent), i))
                .max()
                .unwrap();
            println!(
                "\tif span[0]!={} or span[1]!={} or span[2]!={last}: return false",
                s.parent.0, s.first
            );
        }
        for row in p.nodes.iter() {
            let want = layout_parent(&p, &row).map_or(u32::MAX, |id| id.0);
            println!("\tif cr_layout_parent(parent: {}, arm: {}, defs: {}, arms: q1_view, carriers: q2_view, regions: q3_view, uses: q4_view)!={want}: return false",row.parent.map_or(u32::MAX,|n|n.0),row.arm.map_or(u32::MAX,|n|n.0),p.component_defs.len());
        }
        println!("\treturn true");
    }
    println!("pub fn test_cr_leaf() -> bool:");
    for op in Opcode::ALL {
        let mut code = body(op, 0);
        code.push(Opcode::LoadSlot as u8);
        code.extend([0; 4]);
        println!(
            "\tif cr_literal_argument({})!={}: return false",
            lit(&code),
            is_literal_code(&code)
        );
        println!(
            "\tif cr_external({})!={}: return false",
            lit(&code),
            code_reads_external(&code)
        );
    }
    println!("\treturn true");
}

struct Landing {
    items: exact_plan::Value,
    record: exact_plan::Value,
}
impl exact_core_eval::Scope for Landing {
    fn slot(
        &mut self,
        _: exact_plan::SlotsId,
        _: usize,
    ) -> Result<exact_plan::Value, exact_core_eval::Trap> {
        Ok(self.items.clone())
    }
    fn resource(
        &mut self,
        _: u32,
        _: exact_core_eval::ResourcePart,
        _: usize,
    ) -> Result<exact_plan::Value, exact_core_eval::Trap> {
        Ok(self.items.clone())
    }
    fn mutation(
        &mut self,
        _: usize,
        _: bool,
        _: usize,
    ) -> Result<exact_plan::Value, exact_core_eval::Trap> {
        Ok(self.record.clone())
    }
    fn executable(&self, _: u32) -> Option<std::rc::Rc<[exact_core_eval::Step]>> {
        None
    }
    fn cut(&self, _: Option<u32>) -> Option<u16> {
        None
    }
}
struct Old;
impl exact_core_regions::template::Kept for Old {
    fn identity(&self, _: usize, _: &exact_plan::Value) -> Option<String> {
        None
    }
    fn stands(&self, _: usize, _: &exact_plan::Value) -> Option<usize> {
        None
    }
    fn at(&self, _: usize) -> &str {
        unreachable!()
    }
    fn unique_len(&self, _: bool) -> Option<usize> {
        Some(4)
    }
    fn identity_index(&self, k: &str) -> Option<usize> {
        ["s:a", "s:b", "s:c", "s:d"].iter().position(|s| *s == k)
    }
}

fn landings() {
    use exact_plan::Value;
    let p = simple_plan();
    let f = forest(&p);
    let nums = |xs: &[u32]| Value::list(xs.iter().map(|x| Value::Number(*x as f64)).collect());
    for (n, (runs, places, keys)) in [
        (vec![0, 0, 1, 2, 2, 2], vec![1], "axcd"),
        (vec![0, 0, 1, 2, 2, 2], vec![1], "aacd"),
        (vec![0, 0, 1, 2, 2, 2], vec![1], "abcd"),
        (vec![0, 0, 1, 3, 3, 1], vec![1, 2], "axxd"),
        (vec![0, 0, 4], vec![], "abcd"),
        (vec![0, 0, 3], vec![], "abcd"),
        (vec![2, 0, 4], vec![], "abcd"),
        (vec![0, 1, 4], vec![], "abcd"),
        (vec![0, 0, 0, 0, 0, 4], vec![], "abcd"),
        (vec![0, 0, 4, 9], vec![], "abcd"),
        (vec![0, 0, 3], vec![4], "abcd"),
    ]
    .into_iter()
    .enumerate()
    {
        let items = Value::list(keys.chars().map(|c| Value::str(&c.to_string())).collect());
        let record = Value::record(vec![
            items.clone(),
            nums(&places),
            Value::Unit,
            Value::Unit,
            nums(&runs),
        ]);
        let result = f
            .delivered(0, &p, &mut Landing { items, record }, &Old, |_, _| Some(0))
            .unwrap();
        println!("pub fn test_cr_landing_{n}() -> bool:");
        array("runs", &runs);
        array("places", &places);
        let answers: Vec<_> = result.keyed.iter().map(|(i, _)| u8::try_from(*i).unwrap()).collect();
        println!("\tif not cr_landing_case(runs: runs_view, places: places_view, keys: b\"{keys}\", success: {}, answers: {}): return false\n\treturn true",result.runs.is_some(),lit(&answers));
    }
    // Observe the original debug overflow and its short-circuit order.
    // Keep stderr out of the generated stream while catching this panic.
    println!("pub fn test_cr_run_overflow() -> bool:");
    let special=[0.0, -0.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN, f64::from_bits(1)];
    for value in special {
        println!("\tif cr_place(number: true, bits: {})!={}: return false",value.to_bits(),value as u32);
        #[cfg(regions_decisions)]
        assert_eq!(regions_k::ffi::cr_place(true,value.to_bits()).unwrap(),value as u32);
    }
    for (a,b,len) in [
        (f64::INFINITY, 0., 1.), (0., f64::INFINITY, 1.),
        (5., f64::INFINITY, 1.), (f64::INFINITY, f64::INFINITY, 0.),
        (0., 0., 4.), (0., 0., 5.), (0., 0., f64::NAN), (0., 0., 4.75),
        (1., 0., f64::INFINITY), (-1., f64::NAN, 4.),
    ].into_iter().chain(special.into_iter().flat_map(|x|[(x,0.,4.),(0.,x,4.),(0.,0.,x)])) {
        let items = Value::list("abcd".chars().map(|c| Value::str(&c.to_string())).collect());
        let record = Value::record(vec![
            items.clone(), nums(&[]), Value::Unit, Value::Unit,
            Value::list(vec![Value::Number(a), Value::Number(b), Value::Number(len)]),
        ]);
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            f.delivered(0, &p, &mut Landing { items, record }, &Old, |_, _| Some(0))
        }));
        std::panic::set_hook(hook);
        let tag = match outcome {
            Ok(r) => u32::from(r.unwrap().runs.is_some()),
            Err(e) => {
                let msg = e.downcast_ref::<&str>().copied()
                    .or_else(|| e.downcast_ref::<String>().map(String::as_str));
                assert_eq!(msg, Some("attempt to add with overflow"));
                2
            }
        };
        println!("\tif cr_run_piece(old: 4, size: 4, from_bits: {}, to_bits: {}, len_bits: {})!={tag}: return false",a.to_bits(),b.to_bits(),len.to_bits());
    }
    println!("\treturn true");
}

fn named() {
    use exact_core_regions::mounted::{EventError, Sites};
    use exact_plan::*;
    let mut p = Plan::default();
    p.nodes.to_mut().push(NodesRow {
        node_type: 0,
        arm: None,
        parent: None,
        order: 0,
        bindings: Default::default(),
        handlers: HandlersRange { start: 0, len: 2 },
        surface: None,
    });
    for (i, name) in ["ping", "海"].into_iter().enumerate() {
        let index = u32::try_from(i).unwrap();
        p.strings.push(format!("exact:event:{name}"));
        p.code.to_mut().extend([
            Opcode::Str as u8,
            u8::try_from(index).unwrap(),
            0,
            0,
            0,
            Opcode::Return as u8,
        ]);
        p.args.push(ArgsRow {
            expr: Code {
                offset: index * 6,
                len: 6,
            },
        });
        p.handlers.push(HandlersRow {
            event: EventKind::Message,
            action: ActionsId(index),
            args: ArgsRange {
                start: index,
                len: 1,
            },
        });
        p.actions.push(ActionsRow {
            name: StrId(index),
            params: Default::default(),
            writes: Default::default(),
            body: Default::default(),
        });
    }
    let sites = Sites::default();
    println!("pub fn test_cr_named() -> bool:");
    for text in [
        r#"{"exact:event":"ping","args":[]}"#,
        r#"{"args":[],"exact:event":"海","other":{"foo":[null,",]"]}}"#,
        r#"{"args":[],"exact:event":"\u6d77"}"#,
        r#"{"args":[true],"args":[],"exact:event":"bad","exact:event":"ping"}"#,
        r#"{"args":[],"exact:event":"unknown"}"#,
        r#"{"exact:event":"unknown","args":0}"#,
        r#"{"exact:event":"ping","args":[{},1]}"#,
        r#"{"exact:event":"ping","args":[],"x":1e400}"#,
        r#"{"args":[]}"#,
        "{",
        "null",
        "[]",
    ] {
        let verdict = sites.invocation(
            &p,
            exact_core::SlotId::initial(3),
            Some(NodesId(0)),
            EventKind::Message,
            Some(Value::str(text)),
            &mut Scope,
            None,
        );
        let expected = match verdict {
            Ok((id, args)) => {
                assert!(args.is_empty());
                id.0 as i64
            }
            Err(EventError::ControlPayload(_)) => -1,
            Err(EventError::MissingHandler(_)) => -2,
            other => panic!("{other:?}"),
        };
        println!(
            "\tif not cr_named_case(s: {}, expected: {expected}): return false",
            lit(text.as_bytes())
        );
    }
    println!("\treturn true");
    println!("pub fn test_cr_scalars() -> bool:");
    p.actions[0].params = ParamsRange { start: 0, len: 1 };
    p.params.push(ParamsRow {
        name: StrId(0),
        ty: TypesId(0),
    });
    p.types.push(TypesRow {
        kind: TypeKind::Bool,
        elem: None,
        fields: Default::default(),
        name: StrId(0),
    });
    for (tag, kind, arg) in [
        (1, TypeKind::Number, "1.25"),
        (1, TypeKind::Number, "-0"),
        (1, TypeKind::Number, "1e-10"),
        (1, TypeKind::Number, "true"),
        (2, TypeKind::Bool, "true"),
        (2, TypeKind::Bool, "false"),
        (2, TypeKind::Bool, "null"),
        (4, TypeKind::Unit, "null"),
        (4, TypeKind::Unit, "0"),
        (3, TypeKind::String, r#""\u6d77""#),
        (3, TypeKind::String, "[]"),
    ] {
        p.types[0].kind = kind;
        let text = format!(r#"{{"exact:event":"ping","args":[{arg}]}}"#);
        let result = sites.invocation(
            &p,
            exact_core::SlotId::initial(3),
            Some(NodesId(0)),
            EventKind::Message,
            Some(Value::str(&text)),
            &mut Scope,
            None,
        );
        let expected = match result {
            Ok((id, v)) => {
                assert_eq!(id.0, 0);
                assert_eq!(v.len(), 1);
                match &v[0] {
                    Value::Number(x) => x.to_bits(),
                    Value::Bool(b) => u64::from(*b),
                    Value::Unit => 0,
                    x => x.as_str().unwrap().len() as u64,
                }
            }
            Err(EventError::ControlPayload(_)) => u64::MAX,
            other => panic!("{other:?}"),
        };
        println!(
            "\tif cr_scalar(s: {}, tag: {tag})!={expected}: return false",
            lit(arg.as_bytes())
        );
    }
    println!("\treturn true");
    // An absent option still requires validation of its child graph.
    p.types[0].kind = TypeKind::Option;
    p.types.push(TypesRow{kind:TypeKind::Record,elem:None,fields:FieldsRange{start:0,len:2},name:StrId(0)});
    p.types.push(TypesRow{kind:TypeKind::Number,elem:None,fields:Default::default(),name:StrId(0)});
    for _ in 0..2 { p.fields.push(FieldsRow{name:StrId(0),ty:TypesId(2)}); }
    for (i,(elem,child,name,count)) in [
        (1,2,0,2), (1,0,0,2), (1,2,7,2), (1,2,0,3), (1,3,0,2),
        (2,0,7,3), (0,2,0,2), (3,2,0,2), (u32::MAX,2,0,2),
    ].into_iter().enumerate() {
        p.types[0].elem=(elem!=u32::MAX).then_some(TypesId(elem));
        p.types[1].fields.len=count;
        p.fields[1].ty=TypesId(child);
        p.fields[1].name=StrId(name);
        let result=sites.invocation(&p,exact_core::SlotId::initial(3),Some(NodesId(0)),EventKind::Message,
            Some(Value::str(r#"{"exact:event":"ping","args":[null]}"#)),&mut Scope,None);
        let expect=exact_js_value::PlanShapes::new(&p).shape(TypesId(0)).is_ok();
        match result {
            Ok((_,v))=>assert!(expect && matches!(&v[..], [Value::Option(None)])),
            Err(EventError::ControlPayload(msg))=>{assert!(!expect);assert_eq!(msg,"invalid typed view event");}
            other=>panic!("{other:?}"),
        }
        println!("pub fn test_cr_shape_{i}() -> bool:");
        array("t",&[5,elem,0,0,7,0,0,count,1,0,0,0]);
        array("f",&[2,0,1,child,if name==0 {0} else {u32::MAX},1]);
        array("r",&[0]);
        println!("\tif cr_shapes(types: t_view, fields: f_view, roots: r_view)!={expect}: return false\n\treturn true");
    }
}

struct Prefix;
impl exact_core_regions::template::Kept for Prefix {
    fn stands(&self, i: usize, v: &exact_plan::Value) -> Option<usize> {
        (["a", "b", "c", "d"].get(i).copied() == v.as_str()).then_some(25)
    }
    fn identity(&self, _: usize, _: &exact_plan::Value) -> Option<String> {
        None
    }
    fn at(&self, i: usize) -> &str {
        ["s:a", "s:b", "s:c", "s:d"][i]
    }
    fn unique_len(&self, _: bool) -> Option<usize> {
        Some(4)
    }
    fn identity_index(&self, k: &str) -> Option<usize> {
        ["s:a", "s:b", "s:c", "s:d"].iter().position(|s| *s == k)
    }
}

fn end_edits() {
    use exact_plan::Value;
    let p = simple_plan();
    let f = forest(&p);
    println!("pub fn test_cr_end_edits() -> bool:");
    for s in ["abcdx", "xabcd", "ab", "cd", "axc", "abcd", ""] {
        let items = Value::list(s.chars().map(|c| Value::str(&c.to_string())).collect());
        let answer = f
            .occurrences(
                0,
                &p,
                &mut Landing {
                    items,
                    record: Value::Unit,
                },
                &Prefix,
            )
            .unwrap();
        let (a, b, n) = answer.runs.as_ref().map_or((0, 0, 0), |r| {
            assert_eq!(r.len(), 1);
            r[0]
        });
        println!(
            "\tif not cr_end_case(items: b\"{s}\", old: {a}, new: {b}, len: {n}): return false"
        );
    }
    println!("\treturn true");
}

struct Wide<'a>(&'a str);
impl exact_core_regions::template::Kept for Wide<'_> {
    fn stands(&self, i: usize, _: &exact_plan::Value) -> Option<usize> {
        (i == 0).then_some(25)
    }
    fn identity(&self, _: usize, _: &exact_plan::Value) -> Option<String> { None }
    fn at(&self, i: usize) -> &str { assert_eq!(i, 0); self.0 }
    fn unique_len(&self, _: bool) -> Option<usize> { None }
    fn identity_index(&self, _: &str) -> Option<usize> { None }
}

fn audit_edges() {
    use exact_plan::{NodesId, Plan, Value};
    let mut sites = exact_core_regions::mounted::Sites::default();
    let id = exact_core::SlotId::initial(0);
    sites.mount(&Plan::default(), id, NodesId(u32::MAX), None).unwrap();
    let node = sites.node(id).unwrap().0;
    println!("pub fn test_cr_full_node() -> bool:\n\tvar rows: FixedArray[u64, 9]=fixed_new()");
    println!("\tif cr_sites_mount(edit rows: rows.as_mut_slice(), count: 0, slot: 0, gen: 0, node: {node}, control: CR_NONE, text: b\"\")!=3: return false");
    println!("\treturn cr_node(rows: rows.as_slice().take(3), slot: 0, gen: 0)==4294967296");
    let p = simple_plan();
    let f = forest(&p);
    for name in ["d18446744073709551615:s:a", "d18446744073709551614:s:a"] {
        let hook=std::panic::take_hook();
        std::panic::set_hook(Box::new(|_|{}));
        let result=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||{
            let items=Value::list(vec![Value::str("a"),Value::str("a")]);
            f.occurrences(0,&p,&mut Landing {items,record:Value::Unit},&Wide(name))
        }));
        std::panic::set_hook(hook);
        let Err(e)=result else {panic!("expected checked addition overflow for {name}")};
        let msg=e.downcast_ref::<&str>().copied().or_else(||e.downcast_ref::<String>().map(String::as_str));
        assert_eq!(msg,Some("attempt to add with overflow"));
    }
    for (i, n) in ["4294967294","4294967295","4294967296","+4294967296","18446744073709551613","18446744073709551616"].iter().enumerate() {
        let name = format!("d{n}:s:a");
        let items = Value::list(vec![Value::str("a"),Value::str("a")]);
        let result = f.occurrences(0, &p, &mut Landing { items, record:Value::Unit }, &Wide(&name)).unwrap();
        assert_eq!((result.len,result.runs,result.keyed.len()),(2,None,1));
        let (index, key) = &result.keyed[0];
        assert_eq!((*index,key.bytes,key.own),(1,25,true));
        println!("pub fn test_cr_wide_{i}() -> bool:");
        println!("\tif not cr_wide_key(id: b\"{name}\", pool: b\"{name}s:a\", want: {}): return false\n\treturn true",lit(key.identity.as_bytes()));
    }
}

#[allow(unexpected_cfgs)]
fn leaf_descent() {
    use exact_plan::*;
    println!("pub fn test_cr_nested_leaf() -> bool:");
    for external in [false, true] {
        let mut p = simple_plan();
        p.arms.push(ArmsRow { region: RegionsId(1) });
        p.arms.push(ArmsRow { region: RegionsId(1) });
        let subject = if external { Code{offset:0,len:6} } else { Code{offset:6,len:4} };
        p.regions.push(RegionsRow {
            parent: None, arm: Some(ArmsId(0)), order: 0, kind: RegionKind::When,
            subject, key: Code::default(), arms: ArmsRange {start:1,len:2},
        });
        p.nodes.to_mut().push(NodesRow {
            node_type: 0, arm: Some(ArmsId(2)), parent: None, order: 0,
            bindings: Default::default(), handlers: Default::default(), surface: None,
        });
        let f = forest(&p);
        let found = f.prepare_leaf_plan(0, 1, &p).is_some();
        #[cfg(regions_decisions)]
        if !external {
            // Also compare the contiguous representation on the same forest.
            let mut work=[0;6];
            for (root,expected) in [(0,found),(1,false),(2,found)] {
                assert_eq!(regions_k::ffi::cr_contains(
                    &[0,1,1,2],&[1,1,1,2,0,1,0,0],root,1,&mut work,
                ).unwrap(),expected);
            }
        }
        assert_eq!(found, !external);
        println!("\tif cr_nested_leaf(code: {})!={found}: return false", lit(p.code(subject)));
    }
    println!("\treturn true");
}

// The private member walk gets its expected constructor stream from Rust.
fn member_cases() {
    use exact_js_value::{from_json,Shape};
    use exact_plan::Value;
    let shape=Shape::record(vec![
        ("a".into(),Shape::Option(Shape::List(Shape::Number.into()).into())),
        ("b".into(),Shape::String)
    ]);
    println!("pub fn test_cr_record_oracle() -> bool:");
    for raw in [r#"{"b":"x","a":[1.5,1.5]}"#, r#"{"\u0061":null,"b":"x"}"#] {
        let Value::Record(values)=from_json(&serde_json::from_str(raw).unwrap(),&shape).unwrap() else {unreachable!()};
        let mut events=Vec::new();
        for v in values.iter() {
            match v {
                Value::Option(None)=>events.push(5),
                Value::Option(Some(list))=>{
                    let Value::List(xs)=&**list else {unreachable!()};
                    for x in xs.iter(){assert_eq!(x.as_number(),Some(1.5));events.push(1)}
                    events.extend([7,6]);
                }
                _=>{assert_eq!(v.as_str(),Some("x"));events.push(3)}
            }
        }
        events.extend([8,9]);
        println!("\tif not cr_arg_case(s: {}, wanted: {}): return false",lit(raw.as_bytes()),lit(&events));
    }
    println!("\treturn true");
}

fn descending() {
    use exact_plan::{Plan,NodesId};
    let p=Plan::default();
    let mut sites=exact_core_regions::mounted::Sites::default();
    for i in (0..4096).rev() {
        sites.mount(&p,exact_core::SlotId::initial(i),NodesId(u32::MAX-i),None).unwrap();
    }
    for i in 0..4096 {
        assert_eq!(sites.node(exact_core::SlotId::initial(i)).unwrap().0,u32::MAX-i);
    }
    println!("fn cr_descending_insert(edit rows: Slice[u64]) -> bool:");
    println!("\tvar count: u32=0");
    println!("\tfor j in 0..<64:");
    println!("\t\tlet i=63-j");
    println!("\t\tcount=cr_sites_mount(edit rows: rows, count:, slot: i, gen: 0, node: CR_NONE-i, control: CR_NONE, text: b\"\")");
    println!("\t\tif count!=3+j*6: return false");
    println!("\treturn true");
    println!("");
    println!("pub fn test_cr_descending() -> bool:");
    println!("\tvar rows: FixedArray[u64, 384]=fixed_new()");
    println!("\tif not cr_descending_insert(edit rows: rows.as_mut_slice()): return false");
    for i in 0..64 {
        let node = sites.node(exact_core::SlotId::initial(i)).unwrap().0;
        println!("\tif cr_node(rows: rows.as_slice(), slot: {i}, gen: 0)!={}: return false",u64::from(node)+1);
    }
    println!("\treturn true");
}

mod decisions {
    include!("harvest/decisions.rs");
}

#[allow(unexpected_cfgs)]
fn decision_cases() {
    use exact_core::scene_delta::Field;
    use exact_plan::Code;
    println!("pub fn test_cr_decisions() -> bool:");
    let prior = Code { offset: 3, len: 4 };
    for field in [Field::Text, Field::Role, Field::HostStyle(0)] {
        let text=field.unsets_on_refusal();
        for cached in [false, true] {
            for (offset,len) in [(3,4),(3,5),(2,4)] {
                let expr=Code {offset,len};
                let expect=decisions::binding(field,cached.then_some((prior,())),expr);
                #[cfg(regions_decisions)]
                assert_eq!(regions_k::ffi::cr_binding(text,cached,3,4,offset,len).unwrap(),expect);
                println!("\tif cr_binding(text: {text}, cached: {cached}, prior: 3, size: 4, offset: {offset}, len: {len})!={expect}: return false");
            }
        }
    }
    let wire=|r:Option<u32>| r.map_or(1u64<<32,u64::from);
    for own in [None,Some(7),Some(u32::MAX)] {
        for wanted in [None,Some(7),Some(u32::MAX)] {
            for outer in [0,1,65534,65535] {
                let expect=decisions::depth(own,wanted,outer).map_or(u32::MAX,u32::from);
                #[cfg(regions_decisions)]
                assert_eq!(regions_k::ffi::cr_cut(wire(own),wire(wanted),outer.into()).unwrap(),expect);
                println!("\tif cr_cut(region: {}, wanted: {}, outer: {outer})!={expect}: return false",wire(own),wire(wanted));
            }
        }
    }
    for (i,rows) in [
        [(1,None),(2,Some(3)),(1,Some(9))],
        [(1,Some(1)),(1,Some(3)),(0,None)],
        [(3,None),(1,None),(2,Some(0))],
    ].iter().enumerate() {
        let flat:Vec<_>=rows.iter().flat_map(|&(id,a)| [id,a.unwrap_or(u32::MAX)]).collect();
        let view=array(&format!("links{i}"),&flat);
        for id in 0..=4 {
            let expected=decisions::lookup(rows,id);
            #[cfg(regions_decisions)]
            assert_eq!(regions_k::ffi::cr_fill(&flat,id).unwrap(),expected);
            println!("\tif cr_fill(links: {view}, def: {id})!={expected}: return false");
        }
    }
    println!("\treturn true");
}

mod schedule {
    include!("harvest/schedule.rs");
}

#[allow(unexpected_cfgs)]
fn scheduling() {
    use exact_plan::*;
    let none = u32::MAX;
    for (i, (arms, owners, node, handlers)) in [
        (0, vec![], none, 0),
        (1, vec![none], none, 1),
        (2, vec![none, none], 0, 0),
        (2, vec![], 1, 1),
        (3, vec![0], none, 0),
        (4, vec![3, none, 1, 3, 0, 1, none, 3], 0, 2),
        (1, vec![0, 0, 0, 0], 0, 0),
    ].into_iter().enumerate() {
        let mut p = simple_plan();
        p.arms = (0..arms).map(|_| ArmsRow {region:RegionsId(0)}).collect();
        let mut slot = p.slots[0].clone();
        p.slots.clear();
        for &id in &owners {
            slot.owner = (id!=none).then_some(ArmsId(id));
            p.slots.push(slot.clone());
        }
        let row = &mut p.nodes.to_mut()[0];
        row.arm = (node!=none).then_some(ArmsId(node));
        row.handlers.len = handlers;
        let (groups, active) = schedule::reference(&p).unwrap();
        let total:usize=groups.iter().map(Vec::len).sum();
        let mut lower = vec![0;total];
        let mut order = Vec::new();
        let mut spans = Vec::new();
        for group in groups {
            let begin=order.len() as u64;
            for (slot,id) in group {
                lower[id as usize]=slot.0;
                order.push(id);
            }
            spans.push(((order.len() as u64)<<32)|begin);
        }
        let expected=(u64::from(active)<<32)|total as u64;
        #[cfg(regions_decisions)]
        {
            use regions_k::ffi::{cr_schedule,CrArmedNode};
            let mut ranges=vec![u64::MAX;arms];
            let mut ids=vec![0;owners.len()];
            let mut indices=ids.clone();
            assert_eq!(cr_schedule(&owners,&[CrArmedNode{arm:node,handlers}],&mut ranges,&mut ids,&mut indices).unwrap(),expected);
            assert_eq!(ranges,spans);
            assert_eq!(&ids[..total],lower);
            assert_eq!(&indices[..total],order);
        }
        println!("pub fn test_cr_schedule_{i}() -> bool:");
        array("owners",&owners);
        println!("\tvar nodes: FixedArray[CrArmedNode, 1]=fixed_new()");
        println!("\tnodes[0]=CrArmedNode(arm: {node}, handlers: {handlers})");
        println!("\tvar spans: FixedArray[u64, {}]=fixed_new()",arms.max(1));
        for j in 0..arms {println!("\tspans[{j}]=18446744073709551615");}
        println!("\tvar lower: FixedArray[u32, {}]=fixed_new()",owners.len().max(1));
        println!("\tvar order: FixedArray[u32, {}]=fixed_new()",owners.len().max(1));
        println!("\tlet all=spans.as_mut_slice()");
        println!("\tif cr_schedule(owners: owners_view, nodes: nodes.as_slice(), edit spans: all.take_mut({arms}), edit lower: lower.as_mut_slice(), edit order: order.as_mut_slice())!={expected}: return false");
        for (j,n) in spans.iter().enumerate(){println!("\tif all[{j}]!={n}: return false");}
        for j in 0..total {println!("\tif lower[{j}]!={} or order[{j}]!={}: return false",lower[j],order[j]);}
        println!("\treturn true");
    }
}

mod property {
    include!("harvest/properties.rs");
}

#[allow(unexpected_cfgs)]
fn memo_cases() {
    use std::collections::BTreeMap;
    use exact_core::scene_delta::Field;
    use exact_plan::Code;
    #[cfg(regions_decisions)]
    use regions_k::ffi::*;
    println!("pub fn test_cr_memo_rows() -> bool:");
    println!("\tvar items: FixedArray[CrProperty, 2]=fixed_new()");
    println!("\tvar row=CrProperty(token: 0, cells: 0)");
    println!("\tvar reads: FixedArray[u64, 2]=fixed_new()");
    println!("\treads[0]=1\n\treads[1]=17\n\tvar saved: FixedArray[u64, 2]=fixed_new()");
    println!("\tif not cr_freeze(edit row:, used: 3, reads: reads.as_slice(), edit saved: saved.as_mut_slice()): return false");
    println!("\tif saved[0]!=1 or saved[1]!=17: return false\n\titems[1]=row");
    #[cfg(regions_decisions)]
    let mut memo=CrProperty::default();
    #[cfg(regions_decisions)]
    {
        let mut saved=[0;2];
        assert!(cr_freeze(&mut memo,3,&[1,17],&mut saved).unwrap());
        assert_eq!(saved,[1,17]);
    }
    for (start,id,want) in property::sequence() {
        #[cfg(regions_decisions)]
        assert_eq!(cr_cached(&[CrProperty::default(),memo],start,id).unwrap(),want);
        println!("\tif cr_cached(rows: items.as_slice(), start: {start}, derive: {id})!={want}: return false");
    }
    println!("\tvar last=CrExpression(offset: 0, len: 0, loaded: false)");
    #[cfg(regions_decisions)]
    let mut last=CrExpression::default();
    let mut prior=None;
    for (offset,len,text,ok) in [(2,4,false,true),(2,4,false,true),(5,3,true,true),
                                 (9,6,false,false),(2,4,false,true),(0,0,false,true)] {
        let expr=Code{offset,len};
        let action=decisions::binding(if text {Field::Text}else{Field::Role},prior,expr);
        let replace=action==3 && ok;
        if replace {prior=Some((expr,()));}
        let key=prior.unwrap().0;
        #[cfg(regions_decisions)]
        {
            assert_eq!(cr_publish(&mut last,action,ok,offset,len).unwrap(),replace);
            assert_eq!((last.offset,last.len,last.loaded),(key.offset,key.len,true));
        }
        println!("\tif cr_publish(edit last:, action: {action}, ok: {ok}, offset: {offset}, size: {len})!={replace}: return false");
        println!("\tif not last.loaded or last.offset!={} or last.len!={}: return false",key.offset,key.len);
    }
    println!("\treturn true");
    let mut map=BTreeMap::new();
    #[cfg(regions_decisions)]
    let mut keys=[0u32;4];
    println!("pub fn test_cr_live_slots() -> bool:\n\tvar keys: FixedArray[u32, 4]=fixed_new()");
    for (i,slot) in [0,3,5,u32::MAX].into_iter().enumerate() {
        map.insert(slot,i+1);
        #[cfg(regions_decisions)]
        assert!(cr_stage(&mut keys,i as u32,slot).unwrap());
        println!("\tif not cr_stage(edit keys: keys.as_mut_slice(), count: {i}, slot: {slot}): return false");
        println!("\tif true:\n\t\tlet prefix{i}=keys.as_slice()");
        for id in [0,1,3,4,5,6,u32::MAX] {
            let result=map.get(&id).copied().unwrap_or(0);
            #[cfg(regions_decisions)]
            assert_eq!(cr_locate(&keys[..i+1],id).unwrap() as usize,result);
            println!("\t\tif cr_locate(keys: prefix{i}.take({}), slot: {id})!={result}: return false",i+1);
        }
    }
    println!("\treturn true");
}

mod debit {
    include!("harvest/debit.rs");
}

#[allow(unexpected_cfgs)]
fn gate_state() {
    #[cfg(regions_decisions)]
    use regions_k::ffi::*;
    let cap=exact_plan::strings::MAX_STRING;
    println!("pub fn test_cr_debits() -> bool:");
    println!("\tvar state=CrGateWalk(charged: 0, inside: 3, track: true)");
    for (spent,bytes) in [(0,0),(5,2),(cap-1,1),(cap,1),(usize::MAX-1,1),(usize::MAX-1,2)] {
        for outer in [false,true] {
            for hook in [false,true] {
                let (total,op)=debit::reference(spent,bytes,outer,hook);
                #[cfg(regions_decisions)]
                {
                    let mut state=CrGateWalk{charged:spent as u64,inside:3,track:true};
                    assert_eq!(cr_debit(&mut state,bytes as u64,outer,hook).unwrap(),op);
                    assert_eq!((state.charged,state.inside,state.track),(total as u64,3,true));
                }
                println!("\tstate.charged={spent}");
                println!("\tif cr_debit(edit state:, bytes: {bytes}, outer: {outer}, hook: {hook})!={op}: return false");
                println!("\tif state.charged!={total} or state.inside!=3 or not state.track: return false");
            }
        }
    }
    println!("\treturn true");
    #[cfg(regions_decisions)]
    {
        let mut state=CrGateWalk{inside:4,..Default::default()};
        let mut short=[0;5];
        assert!(cr_gate_walk(&mut state,&mut short,0,4,1,0).is_err());
        assert_eq!((state.inside,short),(4,[0;5]));
        let mut words=[0;10];
        for (event,n,op,level) in [(0,1,1,4),(3,1,1,5),(1,0,2,4),(4,0,0,4)] {
            assert_eq!(cr_gate_walk(&mut state,&mut words,event,0,n,4).unwrap(),op);
            assert_eq!(state.inside,level);
        }
    }
}

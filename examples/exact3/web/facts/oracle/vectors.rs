use exact_plan::{asm::Asm, builder::PlanBuilder, Code, DerivesId, RegionKind, TypeKind, Value};
use serde_json::json;

fn push(bytes: &mut Vec<u8>, table: &mut Vec<u32>, data: &[u8]) {
    table.extend([bytes.len() as u32, data.len() as u32]);
    bytes.extend(data);
}

fn load(b: &mut PlanBuilder, id: DerivesId) -> Code {
    let mut asm = Asm::new();
    asm.load_derive(id);
    b.code(asm)
}

fn guard_cases() {
    let mut b = PlanBuilder::new(0, 0);
    let flag = b.primitive(TypeKind::Bool);
    for name in [
        "#app-data-guard-false",
        "#app-data-guard-true",
        "#app-data-guard-truE",
        "#app-data-guard-true!",
        "",
    ] {
        for v in [Value::Bool(true), Value::Bool(false), Value::Number(1.)] {
            let code = b.constant(&v);
            let d = b.derive(name, flag, code);
            let subject = load(&mut b, d);
            let mut other = Asm::new();
            other.load_derive(d).bool(true);
            let extra = b.code(other);
            for s in [subject, code, extra] {
                let p = b.plan();
                println!(
                    "{}",
                    json!({"op":"branch", "name":name,"body":p.code(code),
                    "id":d.0,"subject":p.code(s),"want":crate::baked_arms::branch(p,s)})
                );
            }
        }
    }
}

fn markers(case: u32) {
    let mut b = PlanBuilder::new(0, 0);
    let flag = b.primitive(TypeKind::Bool);
    let ty = b.record("Reply", &[("ok", flag), ("busy", flag)]);
    let row = Value::record(vec![
        Value::Bool(case & 1 == 0),
        Value::Bool(case & 1 == 1),
        Value::Unit,
        Value::record(vec![Value::str("inside")]),
    ]);
    let res = b.resource("query", "fetch", &[], ty, Some(&row));
    let scalar = b.resource("flag", "fetch", &[], flag, Some(&Value::Bool(true)));
    let missing = b.resource("missing", "fetch", &[], ty, None);
    let mut choices = Vec::new();
    for (resource, field) in [
        (res, 0),
        (res, 1),
        (res, 2),
        (res, 3),
        (res, 4),
        (scalar, 0),
        (missing, 0),
    ] {
        let mut a = Asm::new();
        a.load_resource(resource).field(field);
        choices.push(b.code(a));
    }
    let mut code = choices[1];
    for i in 0..5 {
        let d = b.derive(&format!("alias{i}"), flag, code);
        code = load(&mut b, d);
        choices.push(code);
    }
    let next_id = DerivesId(b.plan().derives.len() as u32);
    let cycle = load(&mut b, next_id);
    b.derive("cycle", flag, cycle);
    choices.push(cycle);
    let mut extra = Asm::new();
    extra.load_resource(res).field(0).bool(true);
    choices.push(b.code(extra));
    choices.push(choices[0]);
    let empty = b.code(Asm::new());
    choices.push(empty);
    for (i, &subject) in choices.iter().enumerate() {
        let kind = if i == 0 && case & 2 != 0 {
            RegionKind::Each
        } else {
            RegionKind::When
        };
        b.region(kind, None, None, i as u32, subject, empty, 2);
    }
    let mut bytes = vec![];
    let (mut derives, mut resources, mut regions) = (Vec::new(), Vec::new(), Vec::new());
    let p = b.plan();
    for d in &p.derives {
        push(&mut bytes, &mut derives, p.str(d.name).as_bytes());
        push(&mut bytes, &mut derives, p.code(d.body));
    }
    for r in &p.resources {
        push(&mut bytes, &mut resources, p.bytes(r.initial));
    }
    for r in &p.regions {
        regions.push((r.kind == RegionKind::When) as u32);
        push(&mut bytes, &mut regions, p.code(r.subject));
    }
    let base = p.derives.len();
    let selected = [case & 4 == 0, true, true];
    let marks = crate::baked_arms::mark(&mut b, &selected);
    let p = b.plan();
    let mut wanted = Vec::new();
    for (id, code) in marks {
        let index = crate::baked_arms::branch(p, code).unwrap();
        let ordinal = u32::from_le_bytes(p.code(code)[1..5].try_into().unwrap());
        wanted.extend([id as u32, (1 - index) as u32, ordinal]);
    }
    let edits = p
        .derives
        .iter()
        .skip(base)
        .map(|d| (p.str(d.name), p.code(d.body)))
        .collect::<Vec<_>>();
    println!(
        "{}",
        json!({"op":"mark", "data":bytes,"derives":derives,"resources":resources,
        "regions":regions,"selected":selected,"want":wanted,"edits":edits})
    );
}

pub fn run() {
    lists();
    plan_cases();
    guard_cases();
    for i in 0..8 {
        markers(i);
    }
}
fn plan_cases() {
    let mut b = PlanBuilder::new(0, 0);
    let flag = b.primitive(TypeKind::Bool);
    let test = b.constant(&Value::Bool(true));
    for i in 0..4 {
        b.timer(10 + i, exact_plan::ActionsId(i), false);
    }
    let g = b.derive("#app-data-guard-true", flag, test);
    let subject = load(&mut b, g);
    let f = b.constant(&Value::Bool(false));
    let g = b.derive("#app-data-guard-false", flag, f);
    let other = load(&mut b, g);
    let empty = b.code(Asm::new());
    let root = b.node(0, None, None, 0, &[], &[], None);
    let (_, a) = b.region(RegionKind::When, Some(root), None, 1, subject, empty, 2);
    for arm in a {
        let n = b.node(0, None, Some(arm), 0, &[], &[], None);
        b.node(0, Some(n), None, 1, &[], &[], None);
        let (_, nested) = b.region(RegionKind::When, Some(n), None, 2, other, empty, 2);
        for id in nested {
            b.node(0, None, Some(id), 0, &[], &[], None);
        }
    }
    let (_, arms) = b.region(RegionKind::When, None, None, 3, test, empty, 2);
    for arm in arms {
        b.node(0, None, Some(arm), 0, &[], &[], None);
    }
    let (_, hidden) = b.region(RegionKind::When, None, None, 4, test, empty, 1);
    let def = b.component_def(
        "Card",
        hidden[0],
        exact_plan::DerivesRange { start: 0, len: 0 },
    );
    b.region(RegionKind::When, None, None, 5, test, empty, 1);
    for order in [6, 4, 0] {
        let parent = if order == 0 { Some(root) } else { None };
        b.component_use(
            exact_plan::ComponentUsesRow {
                def,
                parent,
                arm: None,
                order,
                args: exact_plan::ArgsRange { start: 0, len: 0 },
            },
            &[],
        );
        b.component_slot(exact_plan::ComponentSlotsRow {
            def,
            parent,
            arm: None,
            order,
        });
    }
    let mut p = crate::plan::Plan::new(b.plan());
    let mut nodes = Vec::new();
    let mut regions = Vec::new();
    for row in p.nodes.iter() {
        nodes.extend([
            row.parent.map_or(u32::MAX, |id| id.0),
            row.arm.map_or(u32::MAX, |id| id.0),
        ]);
    }
    for (i, row) in p.regions.iter().enumerate() {
        let choice = p.baked_arms().get(&exact_plan::RegionsId(i as u32));
        regions.extend([
            row.parent.map_or(u32::MAX, |id| id.0),
            row.arm.map_or(u32::MAX, |id| id.0),
            row.arms.start,
            row.arms.len,
            choice.map_or(u32::MAX, |&x| x as u32),
        ]);
    }
    let arms = p.arms.iter().map(|r| r.region.0).collect::<Vec<_>>();
    let want = p.view_nodes().map(|(i, _)| i).collect::<Vec<_>>();
    let live = (0..arms.len())
        .map(|i| p.baked_arm(exact_plan::ArmsId(i as u32)))
        .collect::<Vec<_>>();
    println!(
        "{}",
        json!({"op":"view","nodes":nodes,"arms":arms,"regions":regions,"live":live,"want":want})
    );
    let mut pairs = nodes.clone();
    for row in &p.regions {
        pairs.extend([
            row.parent.map_or(u32::MAX, |id| id.0),
            row.arm.map_or(u32::MAX, |id| id.0),
        ]);
    }
    for row in &p.component_uses {
        pairs.extend([
            row.parent.map_or(u32::MAX, |id| id.0),
            row.arm.map_or(u32::MAX, |id| id.0),
        ]);
    }
    for row in &p.component_slots {
        pairs.extend([
            row.parent.map_or(u32::MAX, |id| id.0),
            row.arm.map_or(u32::MAX, |id| id.0),
        ]);
    }
    let counts = [
        p.nodes.len(),
        p.regions.len(),
        p.component_uses.len(),
        p.component_slots.len(),
    ];
    let component = (0..p.regions.len())
        .map(|i| p.is_component_region(exact_plan::RegionsId(i as u32)))
        .collect::<Vec<_>>();
    for (parent, arm) in [
        (None, None),
        (Some(root), None),
        (None, Some(exact_plan::ArmsId(0))),
        (None, Some(exact_plan::ArmsId(1))),
        (Some(exact_plan::NodesId(3)), None),
    ] {
        let (ns, rs, us, ss) = p.children_all(parent, arm);
        println!(
            "{}",
            json!({"op":"children","pairs":pairs,"counts":counts,"component":component,
            "regions":regions,"arms":arms,"parent":parent.map_or(u32::MAX,|id|id.0),
            "arm":arm.map_or(u32::MAX,|id|id.0),"want":[ns,rs,us,ss]})
        );
    }
    for ids in [None, Some(vec![]), Some(vec![0]), Some(vec![3, 0, 3, 2])] {
        let view = ids.as_ref().map(|v| p.select_timers(v));
        let timers = &view.as_ref().unwrap_or(&p).timers;
        let want = timers.iter().map(|t| t.action.0).collect::<Vec<_>>();
        println!(
            "{}",
            json!({"op":"timers","ids":ids,"count":p.timers.iter().count(),"want":want,"empty":timers.is_empty()})
        );
    }
    for choice in [false, true] {
        for length in [false, true] {
            p.facts.live_style_choice = choice;
            p.facts.live_length = length;
            println!(
                "{}",
                json!({"op":"style","choice":choice,"length":length,"want":p.facts.local_style_turn()})
            );
        }
    }
    for entries in [
        vec![],
        vec![(0u32, String::new())],
        vec![(u32::MAX, "x".repeat(90)), (2, "π🙂".into())],
        vec![(1, "a".repeat(43))],
        vec![(1, "a".repeat(44))],
        vec![(1, "a".repeat(52))],
    ] {
        let map = entries
            .into_iter()
            .collect::<std::collections::BTreeMap<_, _>>();
        let mut words = vec![];
        let mut data = vec![];
        for (&key, lit) in &map {
            words.push(key);
            push(&mut data, &mut words, lit.as_bytes());
        }
        let constants = crate::plan::ConstantDerives::new(map);
        println!(
            "{}",
            json!({"op":"constants","rows":words,"data":data,"want":constants.hash()})
        );
    }
    for active in [false, true] {
        let entries = [(0, 2usize), (1, 0), (7, 1), (9, 3)];
        if active {
            p.facts.route_arms = Some(entries.into_iter().collect());
        }
        for region in [0, 1, 7, 9, 2, 10] {
            let want = p.route_arm(region);
            println!(
                "{}",
                json!({"op":"route","region":region,"active":active,"pairs":entries,"want":want})
            );
        }
    }
}
fn lists() {
    use crate::list_maximum as limits;
    use crate::list_maximum::Carrier;
    use std::num::NonZeroU32;
    for variant in 0..3 {
        let mut b = PlanBuilder::new(0, 0);
        let flag = b.primitive(TypeKind::Bool);
        let text = b.primitive(TypeKind::String);
        let flat = b.list(text);
        let max = b.list_with_maximum(flag, NonZeroU32::new(4294967295));
        let opt = b.option(max);
        let rec = b.record("Box", &[("plain", text), ("x", max), ("opt", opt)]);
        let wrapper = b.list(rec);
        let many = b.list_with_maximum(wrapper, NonZeroU32::new(7));
        let deep = b.option(many);
        let initial = b.constant(&Value::Bool(true));
        b.slot("simple", if variant == 0 { text } else { rec }, initial);
        b.slot("choice", if variant == 0 { flat } else { many }, initial);
        if variant == 2 {
            b.resource("query", "source", &[], flag, None);
        }
        let p = crate::plan::Plan::new(b.plan());
        let mut types = vec![];
        let mut fields = vec![];
        let mut data = vec![];
        for (i, t) in p.types.iter().enumerate() {
            let tag = match t.kind {
                TypeKind::List => 1,
                TypeKind::Option => 2,
                TypeKind::Record => 3,
                _ => 0,
            };
            types.extend([
                tag,
                t.elem.map_or(u32::MAX, |id| id.0),
                t.fields.start,
                t.fields.len,
                p.list_maximum(exact_plan::TypesId(i as u32))
                    .map_or(0, NonZeroU32::get),
            ]);
        }
        for f in p.fields.iter() {
            fields.push(f.ty.0);
            push(&mut data, &mut fields, p.str(f.name).as_bytes());
        }
        let slots = p.slots.iter().map(|s| s.ty.0).collect::<Vec<_>>();
        let mut checks = vec![];
        for asked in [false, true] {
            p.facts.list_maximum.set(asked);
            for dev in [false, true] {
                for (id, carrier) in [
                    Carrier::Transaction,
                    Carrier::Resource,
                    Carrier::Route,
                    Carrier::ScalarRegion,
                ]
                .into_iter()
                .enumerate()
                {
                    let result = limits::runtime(&p, dev, carrier);
                    checks.push(json!([id, asked, dev, result]));
                }
            }
        }
        println!(
            "{}",
            json!({"op":"runtime","types":types,"fields":fields,"slots":slots,
            "extended":crate::resource::sources::extended(&p),"checks":checks})
        );
        let mut visit_data = data.clone();
        let mut visit = Vec::new();
        let ids = [1, 0, 1];
        for id in ids {
            let slot = &p.slots[id as usize];
            visit.push(slot.ty.0);
            push(&mut visit_data, &mut visit, p.str(slot.name).as_bytes());
        }
        for excluded in [vec![], vec![0], vec![0, 2]] {
            p.facts.list_maximum.set(false);
            let want = limits::visit(&p, &ids, &excluded);
            println!(
                "{}",
                json!({"op":"visit","types":types,"fields":fields,"slots":visit,
                "excluded":excluded,"text":visit_data,"want":want,"demand":p.facts.list_maximum.get()})
            );
        }
        for asked in [false, true] {
            p.facts.list_maximum.set(asked);
            p.facts.expr_finite.set(variant != 0);
            let mut script = String::new();
            limits::route_helpers(&p, &mut script);
            println!(
                "{}",
                json!({"op":"helpers","types":types,"fields":fields,"slots":slots,
                "asked":asked,"finite":crate::expr::finite_helper(&p),"want":script})
            );
        }
        if variant != 0 {
            continue;
        }
        for (i, id) in [text, flat, max, opt, rec, wrapper, many, deep]
            .into_iter()
            .enumerate()
        {
            let value = "rows[1]";
            let path = if i == 2 {
                "a\"</script>-->\n\u{2028}\u{2029}\t\\β"
            } else {
                "state"
            };
            let mut cases = Vec::new();
            for mode in 0..5 {
                p.facts.list_maximum.set(false);
                let result = match mode {
                    0 => limits::limit(&p, id, value, None),
                    1 => limits::limit(&p, id, value, Some(path)),
                    2 => limits::write(&p, id, value.into(), path),
                    3 => limits::admit(&p, id, value.into(), path),
                    _ => limits::without_carrier(&p, id, path, value),
                };
                cases.push(json!([mode, result, p.facts.list_maximum.get()]));
            }
            println!(
                "{}",
                json!({"op":"list","types":types,"fields":fields,"data":data,"id":id.0,
                "value":value,"path":path,"contains":limits::contains(&p,id),"cases":cases})
            );
        }
    }
}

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
    hints();
    navigations();
    address_cases();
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

// Long-list hints: the original test sources of web/tests/list_decl.rs and
// further sources for paths those tests leave out. Each case records the
// release build's own `long_list_hints` and the tables K reads.
fn hint_sources() -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../apps/web-fixture/long-list");
    let fixture = std::fs::read_to_string(dir.join("app.contract")).unwrap();
    let decl = " content-visibility=\"auto\" contain-intrinsic-height=\"auto 36px\"";
    let mut out: Vec<(String, String)> = vec![
        ("fixture".into(), fixture.clone()),
        ("fixture-control".into(), fixture.replace(decl, "")),
    ];
    let with_decl = "component App:\n  view:\n    column:\n      for i in range(250) key=i:\n        view height=36 content-visibility=\"auto\" contain-intrinsic-height=\"auto 36px\":\n          text `Row ${i}`\n";
    out.push(("static-decl".into(), with_decl.into()));
    out.push(("static".into(), with_decl.replace(decl, "")));
    out.push(("defaults".into(), "component App:\n  view:\n    column:\n      view testId=\"def\" height=36 content-visibility=\"visible\" contain-intrinsic-height=\"none\":\n        text \"Default\"\n".into()));
    out.push(("bound".into(), "component App:\n  state skip = false\n  action toggle:\n    skip = !skip\n  view:\n    column:\n      button press=toggle:\n        text \"Toggle\"\n      view testId=\"row\" height=36 content-visibility=(skip ? \"auto\" : \"visible\") contain-intrinsic-height=(skip ? \"auto 36px\" : \"none\"):\n        text \"Item\"\n".into()));
    let header = "type Row = {\n  id: string,\n  title: string,\n}\n\nsource loadRows() -> Row[]:\n  url \"https://example.test/rows\"\n";
    let r199 = "component App:\n  view:\n    column:\n      for i in range(199) key=i:\n        view height=36:\n          text `${i}`\n";
    out.push(("range199".into(), r199.into()));
    out.push(("range200".into(), r199.replace("range(199)", "range(200)")));
    out.push(("range-fraction".into(), r199.replace("range(199)", "range(250.5)")));
    out.push(("range-negative".into(), r199.replace("range(199)", "range(-3)")));
    out.push(("range-huge".into(), r199.replace("range(199)", "range(1e9)")));
    out.push(("small".into(), "component App:\n  view:\n    column:\n      for i in [1, 2, 3] key=i:\n        view height=36:\n          text `${i}`\n".into()));
    let big: Vec<String> = (0..200).map(|i| i.to_string()).collect();
    out.push(("literal200".into(), r199.replace("range(199)", &format!("[{}]", big.join(", ")))));
    out.push(("literal199".into(), r199.replace("range(199)", &format!("[{}]", big[..199].join(", ")))));
    let resource = |wrapper: &str, row: &str| {
        format!("{header}component App:\n  resource rows = loadRows() as shape Row[] else empty()\n  view:\n    {wrapper}:\n      for r in rows key=r.id:\n        view{row}:\n          text r.title\n")
    };
    for (i, wrapper) in [
        "scroll height=400",
        "list virtualized=true estimated-item-height=36 height=400",
        "column height=400 overflow-y=\"auto\"",
        "column height=400 overflow=\"scroll\"",
        "column height=400 overflow=\"hidden\"",
        "column height=400 overflow-y=\"hidden\"",
        "column height=400 overflow=\"clip\"",
        "column height=400 overflow-x=\" Visible \"",
        "column height=400 overflow-y=\"CLIP\"",
        "scroll height=400 overflow-y=\"visible\"",
        "scroll height=400 overflow-x=\"visible\"",
        "column height=400 overflow-y=(1 + 1)",
    ]
    .into_iter()
    .enumerate()
    {
        out.push((format!("wrapper{i}"), resource(wrapper, " height=36")));
    }
    for (i, row) in [
        " min-height=44",
        " height=\"36.5px\"",
        " height=\"2.5rem\"",
        "",
        " height=\"auto\"",
        " height=\"50%\"",
        " height=36 content-visibility=\"visible\"",
        " height=\"auto\" min-height=\"12px\"",
        " height=\" 40PX \"",
        " height=-4",
    ]
    .into_iter()
    .enumerate()
    {
        out.push((format!("row{i}"), resource("column", row)));
    }
    out.push(("multi".into(), "routes nav:\n  home \"/\" render=build\n  items \"/items\" render=build\n\ncomponent App:\n  view:\n    column:\n      if top(nav).name == \"items\":\n        for i in range(220) key=i:\n          view height=36:\n            text `${i}`\n      else:\n        text \"Home\"\n".into()));
    out.push(("multi-three".into(), "routes nav:\n  home \"/\" render=build\n  items \"/items\" render=build\n  more \"/more\" render=build\n\ncomponent App:\n  view:\n    column:\n      if top(nav).name == \"items\":\n        for i in range(220) key=i:\n          view height=36:\n            text `${i}`\n      if top(nav).name == \"more\":\n        for i in range(230) key=i:\n          view min-height=20:\n            text `${i}`\n      text \"Home\"\n".into()));
    out.push(("constant-if".into(), "component App:\n  view:\n    column:\n      if true:\n        for i in range(300) key=i:\n          view height=30:\n            text `${i}`\n      if false:\n        for i in range(300) key=i:\n          view height=31:\n            text `${i}`\n      else:\n        for i in range(300) key=i:\n          view height=32:\n            text `${i}`\n".into()));
    let reply = |field: &str| format!("type Row = {{ id: number }}\ntype Reply = {{ few: Row[2], many: Row[] }}\nsource load() -> Reply:\n  url \"https://bounds.example/reply\"\ncomponent App:\n  resource reply = load() as shape Reply else empty()\n  view:\n    column:\n      for r in reply.{field} key=r.id:\n        view height=36:\n          text r.id.toString()\n");
    out.push(("reply-many".into(), reply("many")));
    out.push(("reply-few".into(), reply("few")));
    out.push(("reply-derive".into(), reply("many").replace("  view:", "  derive whole = reply\n  view:").replace("reply.many key", "whole.many key")));
    out.push(("reply-derive-few".into(), reply("few").replace("  view:", "  derive whole = reply\n  view:").replace("reply.few key", "whole.few key")));
    let bounded = include_str!("../tests/fixtures/list-maximum-reply.contract");
    let bounded_list = format!("{bounded}\n      for r in rows key=r.id:\n        view height=36:\n          text r.id.toString()\n");
    out.push(("bounded2".into(), bounded_list.clone()));
    out.push(("bounded199".into(), bounded_list.replace("Row[2]", "Row[199]")));
    out.push(("bounded200".into(), bounded_list.replace("Row[2]", "Row[200]")));
    let derived = "type Row = {\n  id: number,\n}\nsource load() -> Row[2]:\n  url \"https://bounds.example/rows\"\ncomponent App:\n  resource rows = load() as shape Row[2] else empty()\n  derive shown = rows.filter(r => r.id > 0)\n  view:\n    column:\n      for r in shown key=r.id:\n        view height=36:\n          text r.id.toString()\n";
    out.push(("derived2".into(), derived.into()));
    out.push(("derived-long".into(), derived.replace("Row[2]", "Row[]")));
    out.push(("derived-chain".into(), derived.replace("Row[2]", "Row[]").replace("  view:", "  derive again = shown\n  derive third = again\n  view:").replace("in shown key", "in third key")));
    out.push(("state".into(), "component App:\n  state rows = [\"A\", \"B\", \"C\", \"D\", \"E\"]\n  state query = \"\"\n  derive shown = query == \"\" ? rows : rows.filter(r => r == query)\n  action edit(value: string):\n    query = value\n  view:\n    column:\n      input value=query input=edit aria-label=\"Filter\"\n      for r in rows key=r:\n        view height=36:\n          text r\n      for r in shown key=r:\n        view height=36:\n          text r\n".into()));
    out.push(("intrinsic".into(), "component App:\n  view:\n    column:\n      view testId=\"int\" contain-intrinsic-height=\"auto 36px\":\n        text \"Int\"\n      view testId=\"frac\" contain-intrinsic-height=\"auto 36.5px\":\n        text \"Frac\"\n".into()));
    out.push(("two-rows".into(), "component App:\n  view:\n    column:\n      for i in range(400) key=i:\n        view height=36:\n          text `${i}`\n        view height=12:\n          text \"x\"\n".into()));
    out.push(("nested".into(), "component App:\n  view:\n    column:\n      scroll height=300:\n        column:\n          for i in range(400) key=i:\n            view height=36:\n              text `${i}`\n      for j in range(500) key=j:\n        view height=\"18px\":\n          text `${j}`\n".into()));
    out
}

// The styles owner's printed pixel length (list_hint::literal_length).
fn hint_length(p: &crate::plan::Plan, code: exact_plan::Code, id: exact_kernel_style::StyleId) -> Option<String> {
    use exact_kernel_style::{Dimension, RowValue, StyleProps, StyleValue};
    use exact_plan::{bytecode::instructions, Opcode, StrId};
    let mut ops = instructions(p.code(code));
    let value = ops.next()?.ok()?;
    if ops.next()?.ok()?.op != Opcode::Return || ops.next().is_some() {
        return None;
    }
    let value = match value.op {
        Opcode::Number => Value::Number(value.number),
        Opcode::Str => Value::str(p.str(StrId(value.args[0] as u32))),
        _ => return None,
    };
    let sv = match &value {
        Value::Number(n) if n.is_finite() && *n >= 0.0 => StyleValue::Number(*n),
        other if other.as_str().is_some() => {
            let t = other.as_str().unwrap().trim().to_ascii_lowercase();
            let n: f64 = t.strip_suffix("px")?.parse().ok()?;
            if !n.is_finite() || n < 0.0 {
                return None;
            }
            StyleValue::Text(t.into())
        }
        _ => return None,
    };
    exact_kernel_style::style::link_segments();
    let mut props = StyleProps::default();
    props.set_dynamic(id, &sv).ok()?;
    if props.relative.get(id).is_some()
        || !matches!(props.get(id), RowValue::Dimension(Dimension::Points(_)))
    {
        return None;
    }
    let formatted =
        crate::projection::styles::value(&props, id, crate::projection::styles::Printer::Length, p).ok()?;
    (!formatted.is_empty() && formatted != "auto" && formatted != "unset").then_some(formatted)
}

fn hint_location(found: Option<(&std::path::Path, (contract_syntax::Span, contract_syntax::Span))>, app: &std::path::Path) -> Option<String> {
    found.map(|(path, (start, _))| {
        let rel = path.strip_prefix(app).unwrap_or(path);
        format!("{}:{}:{}", rel.to_string_lossy(), start.line, start.col)
    })
}

fn hints() {
    use exact_kernel_style::{NodeType, StyleId};
    use exact_plan::{ArmsId, BindingKind, RegionKind, RegionsId};
    use std::collections::BTreeMap;
    assert_eq!(
        [StyleId::Height as u16, StyleId::MinHeight as u16, StyleId::OverflowX as u16, StyleId::OverflowY as u16, StyleId::ContentVisibility as u16],
        [1, 3, 33, 34, 252]
    );
    assert_eq!([NodeType::ScrollView as u8, NodeType::List as u8], [3, 4]);
    let root = std::path::PathBuf::from(std::env::var("TMPDIR").unwrap()).join("hint-apps");
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../apps/web-fixture/long-list/app.json");
    for (name, source) in hint_sources() {
        let dir = root.join(&name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::copy(&fixture, dir.join("app.json")).unwrap();
        std::fs::write(dir.join("app.contract"), &source).unwrap();
        let built = crate::build(&crate::Build {
            app: dir.clone(),
            out: dir.join("out"),
            development: false,
            fragment: None,
        });
        if built.exit_code != 0 {
            eprintln!("hint case {name} is refused by the build");
            continue;
        }
        let want = built.result.get("long_list_hints").map_or(String::new(), |v| v.to_string());
        let app = dir.canonicalize().unwrap();
        let mut census = crate::census::Census::default();
        let (compiled, map) = crate::build_entry::compile_publication(&app.join("app.contract"), &mut census).unwrap();
        let plan = crate::plan::Plan::new(&compiled);
        let routes = if crate::routes::enabled(&plan) {
            crate::routes::documents(&plan, false).unwrap().0
        } else {
            crate::routes::literal_documents(&plan).unwrap()
        };
        let mut text = Vec::new();
        let mut code = Vec::new();
        let mut span = |bytes: &mut Vec<u8>, data: &[u8]| {
            let at = bytes.len() as u32;
            bytes.extend(data);
            [at, data.len() as u32]
        };
        let none = u32::MAX;
        let opt = |id: Option<u32>| id.unwrap_or(none);
        // Indexed name guards: unmatched_name_guard under a selection that holds only the sparse key.
        let mut sparse = plan.selection();
        sparse.facts.route_arms = Some(BTreeMap::from([(u32::MAX, 0)]));
        let mut regions = Vec::new();
        for (i, r) in plan.regions.iter().enumerate() {
            let kind = match r.kind {
                RegionKind::When => 0,
                RegionKind::Match => 1,
                RegionKind::Each => 2,
            };
            let baked = plan.baked_arms().get(&RegionsId(i as u32)).map_or(none, |&x| x as u32);
            let subject = span(&mut code, plan.code(r.subject));
            let scope = crate::projection::props::site_scope(&plan, r.parent, r.arm);
            let (tag, len) = match crate::expr::constant(&plan, r.subject, &scope) {
                None => (0, 0),
                Some(Value::Bool(false)) => (1, 0),
                Some(Value::Bool(true)) => (2, 0),
                Some(Value::List(items)) => (3, items.len() as u32),
                Some(_) => (4, 0),
            };
            let indexed = crate::regions::unmatched_name_guard(&sparse, i as u32) as u32;
            let loc = hint_location(map.region(i), &app).map_or([none, 0], |s| span(&mut text, s.as_bytes()));
            regions.extend([kind, opt(r.parent.map(|p| p.0)), opt(r.arm.map(|a| a.0)), r.arms.start, r.arms.len, baked]);
            regions.extend(subject);
            regions.extend([tag, len, indexed]);
            regions.extend(loc);
        }
        let arms: Vec<u32> = plan.arms.iter().map(|a| a.region.0).collect();
        let mut nodes = Vec::new();
        for (i, n) in plan.nodes.iter().enumerate() {
            let loc = hint_location(map.node(i), &app).map_or([none, 0], |s| span(&mut text, s.as_bytes()));
            nodes.extend([opt(n.parent.map(|p| p.0)), opt(n.arm.map(|a| a.0)), n.node_type as u32, n.bindings.start, n.bindings.len]);
            nodes.extend(loc);
        }
        let mut bindings = Vec::new();
        for i in 0..plan.bindings.len() {
            let b = plan.binding(exact_plan::BindingsId(i as u32));
            let style = b.kind == BindingKind::Style;
            let length = [StyleId::Height, StyleId::MinHeight]
                .into_iter()
                .find(|id| style && *id as u16 == b.id)
                .and_then(|id| hint_length(&plan, b.expr, id));
            let expr = span(&mut code, plan.code(b.expr));
            let printed = length.map_or([none, 0], |s| span(&mut text, s.as_bytes()));
            bindings.extend([style as u32, b.id as u32, b.written as u32]);
            bindings.extend(expr);
            bindings.extend(printed);
        }
        let mut strs = Vec::new();
        for s in plan.strings.iter() {
            strs.extend(span(&mut text, s.as_bytes()));
        }
        let mut types = vec![];
        let mut fields = vec![];
        for (i, t) in plan.types.iter().enumerate() {
            let tag = match t.kind {
                TypeKind::List => 1,
                TypeKind::Option => 2,
                TypeKind::Record => 3,
                _ => 0,
            };
            types.extend([tag, t.elem.map_or(none, |id| id.0), t.fields.start, t.fields.len,
                plan.list_maximum(exact_plan::TypesId(i as u32)).map_or(0, std::num::NonZeroU32::get)]);
        }
        for f in plan.fields.iter() {
            fields.push(f.ty.0);
            fields.extend(span(&mut text, plan.str(f.name).as_bytes()));
        }
        let mut derives = Vec::new();
        for d in plan.derives.iter() {
            derives.push(d.ty.0);
            derives.extend(span(&mut code, plan.code(d.body)));
        }
        let resources: Vec<u32> = plan.resources.iter().map(|r| r.ty.0).collect();
        let mut table = Vec::new();
        let mut cache = crate::list_hint::Cache::default();
        let mut direct = BTreeMap::new();
        for (url, file) in &routes {
            let runner = plan.boot(url).unwrap();
            let selection = crate::regions::selection(&plan, &runner);
            crate::list_hint::collect_cached(&plan, &selection, &map, &app, file, &mut cache, &mut direct);
            table.extend(span(&mut text, file.as_bytes()));
            table.push(selection.len() as u32);
            for (region, arm) in &selection {
                table.extend([*region, *arm as u32]);
            }
        }
        let mut wrote = serde_json::Value::Null;
        crate::list_hint::attach(&mut wrote, &direct);
        let rebuilt = wrote.get("long_list_hints").map_or(String::new(), |v| v.to_string());
        assert_eq!(rebuilt, want, "{name}: rebuilt inputs differ from the release build");
        let _ = ArmsId(0);
        println!(
            "{}",
            json!({"op":"hints","name":name,"regions":regions,"arms":arms,"nodes":nodes,
            "bindings":bindings,"strs":strs,"types":types,"fields":fields,"derives":derives,
            "resources":resources,"routes":table,"code":code,"text":text,"want":want})
        );
    }
}

const NAV_SOURCE: &str = r#"routes nav:
  home "/" render=build
  about "/about" render=build
  notfound render=build

component App:
  state count = 1
  action follow(url: string):
    nav = push(nav, url)
  action other(url: string):
    nav = go(nav, url)
  action inc:
    count = count + 1
  action counted(url: string):
    nav = push(nav, url)
    count = count + 1
  view:
    column navigationKey=`${top(nav).id}` navigate=follow testId="navigator":
      link href=path("about") press=follow(path("about")) testId="match":
        text "About"
      link href=path("about") press=follow(path("home")) testId="mismatch":
        text "Mismatch"
      link href=path("about") press=other(path("about")) testId="go":
        text "Go"
      button press=follow(path("about")) testId="plain":
        text "Plain"
      button press=inc testId="inc":
        text `${count}`
      link testId="late" aria-label="Late" href=path("home") press=follow(path("home")):
        text "Late"
      link href=path("about") press=counted(path("about")) testId="counted":
        text "Counted"
"#;

fn nav_sources() -> Vec<(String, std::path::PathBuf)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    let mut stack = vec![root.join("tests")];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "contract") {
                let text = std::fs::read_to_string(&path).unwrap();
                if text.contains("href=") || text.contains("navigate=") {
                    found.push((path.strip_prefix(root).unwrap().display().to_string(), path));
                }
            }
        }
    }
    found.sort();
    let synthetic = std::path::PathBuf::from(std::env::var("TMPDIR").unwrap()).join("nav-app.contract");
    std::fs::write(&synthetic, NAV_SOURCE).unwrap();
    found.insert(0, ("synthetic".into(), synthetic));
    found
}

// snapshot::navigation over every node, with and without anchor, under no
// route inputs and under the release's lowered inputs.
fn navigations() {
    use std::collections::HashMap;
    assert_eq!(
        [exact_plan::EventKind::Press as u32, exact_plan::EventKind::Navigate as u32, exact_kernel_style::PropId::Href as u32],
        [0, 13, 14]
    );
    for (name, path) in nav_sources() {
        let mut census = crate::census::Census::default();
        let (compiled, _) = match crate::build_entry::compile_publication(&path, &mut census) {
            Ok(x) => x,
            Err(e) => {
                eprintln!("navigation case {name} does not compile: {e:?}");
                continue;
            }
        };
        payload_row(&compiled, &name);
        let base = crate::plan::Plan::new(&compiled);
        let lowered = crate::routes::lowered_inputs(&base, false);
        let mut variants = vec![std::collections::BTreeSet::new()];
        if !lowered.is_empty() {
            variants.push(lowered);
        }
        for inputs in variants {
            let mut plan = crate::plan::Plan::new(&compiled);
            plan.facts.route_inputs = inputs.clone();
            let mut code: Vec<u8> = Vec::new();
            let mut seen: HashMap<Vec<u8>, [u32; 2]> = HashMap::new();
            let mut span = |data: &[u8]| {
                *seen.entry(data.to_vec()).or_insert_with(|| {
                    let at = code.len() as u32;
                    code.extend(data);
                    [at, data.len() as u32]
                })
            };
            let mut nodes = Vec::new();
            for n in plan.nodes.iter() {
                nodes.extend([n.handlers.start, n.handlers.len, n.bindings.start, n.bindings.len]);
            }
            let mut handlers = Vec::new();
            for h in plan.handlers.iter() {
                handlers.extend([h.event as u32, h.action.0, h.args.start, h.args.len]);
            }
            let mut bindings = Vec::new();
            for i in 0..plan.bindings.len() {
                let b = plan.binding(exact_plan::BindingsId(i as u32));
                let kind = if b.kind == exact_plan::BindingKind::Prop { 0 } else { 1 };
                bindings.extend([kind, b.id as u32]);
                bindings.extend(span(plan.code(b.expr)));
            }
            let mut args = Vec::new();
            for a in plan.args.iter() {
                args.extend(span(plan.code(a.expr)));
            }
            let mut actions = Vec::new();
            for a in plan.actions.iter() {
                actions.extend(span(plan.code(a.body)));
            }
            let router = plan.router.map_or(u32::MAX, |r| r.0);
            let mut want = Vec::new();
            for i in 0..plan.nodes.len() {
                for anchor in [false, true] {
                    want.push(crate::snapshot::navigation(&plan, exact_plan::NodesId(i as u32), anchor) as u32);
                }
            }
            let inputs: Vec<u32> = inputs.iter().map(|&i| i as u32).collect();
            println!(
                "{}",
                json!({"op":"navigation","name":name,"router":router,"nodes":nodes,"handlers":handlers,
                "bindings":bindings,"args":args,"actions":actions,"inputs":inputs,"code":code,"want":want})
            );
        }
    }
}

const ADDRESS_EXTRA: &[&str] = &[r#"routes nav:
  home "/":
    item "/items/:id"
component App:
  state draft = ""
  state open = true
  state shown = true
  action edit(value: string):
    draft = value
  action search(value: string):
    nav = push(nav, path("item", "search") + `?q=${value}`)
  action next:
    nav = push(nav, path("item", "ordinary"))
  view:
    column:
      text top(nav).url
      column input=search:
        if open:
          if shown:
            input type="password" value=draft input=edit aria-label="Nested"
      button press=next:
        text "Next"
"#, r#"component App:
  state draft = ""
  state checked = false
  action edit(value: string):
    draft = value
  action keep(value: bool):
    checked = value
  view:
    column:
      input type="password" value=draft input=edit aria-label="Secret"
      input type="checkbox" checked=checked input=keep aria-label="Check"
"#, r#"component App:
  state draft = ""
  action edit(value: string):
    draft = value
  view:
    column:
      input type="password" value=draft change=edit aria-label="Changed"
"#, r#"component App:
  state draft = ""
  state carried = "unset"
  action edit(value: string):
    draft = value
  action carry(x: number, y: number, e: ScrollEvent):
    match e.firstVisibleKey:
      some(key):
        carried = key
      none:
        carried = "missing"
  view:
    column:
      input type="password" value=draft input=edit aria-label="Password"
      scroll height=120 overflow-y="auto" scroll=carry:
        for i in range(3) key=`${draft}-${i}`:
          row height=80:
            text `Row ${i}`
"#];

thread_local! {
    static ADDRESS_SOURCES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub(crate) fn address_case(source: &str) {
    ADDRESS_SOURCES.with(|s| s.borrow_mut().push(source.to_string()));
}

fn address_text(text: &mut Vec<u8>, s: &str) -> [u32; 2] {
    let at = text.len() as u32;
    text.extend(s.as_bytes());
    [at, s.len() as u32]
}

// url_arguments tables: fetches (source name, url span, first part, part
// count), parts (name span). want is the flattened map or the error.
fn url_rows(plan: &exact_plan::Plan, name: &str) {
    let web = crate::plan::Plan::new(plan);
    let mut text = Vec::new();
    let mut fetches = Vec::new();
    let mut parts = Vec::new();
    for f in plan.fetches.iter() {
        fetches.push(plan.sources[f.source.0 as usize].name.0);
        fetches.extend(address_text(&mut text, plan.str(f.url)));
        fetches.extend([parts.len() as u32 / 2, f.params.len]);
        for (n, _) in plan.fetch_parts(f.params) {
            parts.extend(address_text(&mut text, n));
        }
    }
    let mut names = Vec::new();
    for f in plan.fetches.iter() {
        names.extend(address_text(&mut text, plan.str(plan.sources[f.source.0 as usize].name)));
    }
    let (want, error) = match crate::address_check::url_arguments(&web) {
        Ok(map) => {
            let mut words = Vec::new();
            for (source, positions) in map {
                words.extend([source.0, positions.len() as u32]);
                words.extend(positions.iter().map(|&p| p as u32));
            }
            (words, String::new())
        }
        Err(e) => (Vec::new(), e),
    };
    println!(
        "{}",
        json!({"op":"urls","name":name,"fetches":fetches,"parts":parts,"names":names,"text":text,"want":want,"error":error})
    );
}

fn url_cases() {
    // (source, url, params) per fetch.
    let cases: &[(&str, &[(usize, &str, &[&str])])] = &[
        ("plain", &[(0, "https://a.example/x", &["q"])]),
        ("one", &[(0, "https://a.example/{q}", &["q"])]),
        ("order", &[(0, "/{b}/{a}/{b}", &["a", "b", "c"])]),
        ("secret", &[(0, "/{secret:key}/{q}", &["q"])]),
        ("only secret", &[(0, "/{secret:q}", &["q"])]),
        ("duplicate name", &[(0, "/{q}", &["q", "r", "q"])]),
        ("undeclared", &[(0, "/{missing}", &["q"])]),
        ("unclosed", &[(0, "/{q", &["q"])]),
        ("stray close", &[(0, "/}{q}}", &["q"])]),
        ("open inside", &[(0, "/{{q}", &["q", "{q"])]),
        ("empty part", &[(0, "/{}", &["q"])]),
        ("empty name", &[(0, "/{}", &["q", ""])]),
        ("later replaces", &[(0, "/{a}", &["a", "b"]), (0, "/{b}", &["a", "b"])]),
        ("later empty keeps", &[(0, "/{a}", &["a", "b"]), (0, "/plain", &["a", "b"])]),
        ("two sources", &[(1, "/{x}", &["x"]), (0, "/{y}/{z}", &["y", "z"])]),
        ("second refused", &[(0, "/{a}", &["a"]), (1, "/{b", &["b"])]),
        ("first refused", &[(1, "/{nope}", &["b"]), (0, "/{a", &["a"])]),
        ("utf8", &[(0, "/\u{e9}/{caf\u{e9}}", &["caf\u{e9}"])]),
        ("secret prefix only", &[(0, "/{secret:}", &["q"])]),
        ("secret colon", &[(0, "/{secret}", &["secret"])]),
    ];
    for (name, fetches) in cases {
        let mut b = PlanBuilder::new(0, 0);
        let ty = b.primitive(TypeKind::String);
        let sources = [b.source("beta", &[], ty), b.source("alpha", &[], ty)];
        for (source, url, params) in fetches.iter() {
            b.fetch(sources[*source], "GET", url, "", params, &[], "", "", "");
        }
        match b.finish() {
            Ok(plan) => url_rows(&plan, name),
            Err(e) => eprintln!("url case {name} is refused by the plan: {e:?}"),
        }
    }
}

// carries over every Stdlib ordinal, PROPERTIES with names, url_arguments
// on built and harvested plans, and every credential finding of the
// sources web/tests/routes/address_refusal.rs publishes.
fn address_cases() {
    use exact_plan::Stdlib;
    let carries: Vec<u32> = Stdlib::ALL
        .iter()
        .enumerate()
        .map(|(i, f)| {
            assert_eq!(*f as usize, i);
            crate::address_check::carries(*f) as u32
        })
        .collect();
    println!("{}", json!({"op":"carries","want":carries}));
    let ids: Vec<u32> = crate::address_check::PROPERTIES.iter().map(|p| *p as u32).collect();
    let names: Vec<&str> = crate::address_check::PROPERTIES.iter().map(|p| p.name()).collect();
    println!("{}", json!({"op":"properties","ids":ids,"names":names}));
    url_cases();
    crate::address_refusal_cases::all();
    // Beyond the test file: a field two regions deep under a delegating
    // column, so the container walk follows arms through regions with no
    // parent node.
    for source in ADDRESS_EXTRA {
        address_case(source);
    }
    let mut sources = ADDRESS_SOURCES.with(|s| s.borrow().clone());
    let mut seen = std::collections::BTreeSet::new();
    sources.retain(|s| seen.insert(s.clone()));
    let root = std::path::PathBuf::from(std::env::var("TMPDIR").unwrap()).join("address-apps");
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/routes/history-app.json");
    for (i, source) in sources.iter().enumerate() {
        let app = root.join(i.to_string()).join("app");
        let _ = std::fs::remove_dir_all(&app);
        std::fs::create_dir_all(&app).unwrap();
        std::fs::copy(&manifest, app.join("app.json")).unwrap();
        std::fs::write(app.join("app.contract"), source).unwrap();
        let mut census = crate::census::Census::default();
        let (compiled, map) = match crate::build_entry::compile_publication(&app.join("app.contract"), &mut census) {
            Ok(x) => x,
            Err(e) => {
                eprintln!("address case {i} does not compile: {e:?}");
                continue;
            }
        };
        if !compiled.fetches.is_empty() {
            url_rows(&compiled, &format!("address case {i}"));
        }
        let findings = match crate::address_check::diagnostics(&compiled, &map, &app) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("address case {i} refuses: {e}");
                continue;
            }
        };
        payload_row(&compiled, &format!("address case {i}"));
        let leaks = crate::visit_writes::addresses(&compiled).unwrap();
        let plan = crate::plan::Plan::new(&compiled);
        let mut text = Vec::new();
        let mut rows = Vec::new();
        let mut words = Vec::new();
        for (field, sink) in &leaks {
            use crate::address_check::Sink;
            let s = |id: exact_plan::StrId| compiled.str(id).to_string();
            let (kind, mutation, source, property, a, b, c) = match *sink {
                Sink::Route { action, .. } => (0, 0, 0, 0, s(compiled.actions[action].name), String::new(), String::new()),
                Sink::Resource(id) => (1, 0, 0, 0, s(compiled.resources[id].name), s(compiled.resources[id].source), String::new()),
                Sink::Mutation { action, mutation, source } => {
                    (2, mutation as u32, source.0, 0, s(compiled.mutations[mutation].name), s(source), s(compiled.actions[action].name))
                }
                Sink::Property { property, .. } => (3, 0, 0, property as u32, String::new(), String::new(), String::new()),
            };
            rows.extend([*field as u32, kind, mutation, source]);
            let range = crate::provenance::range(&map, *field, &app).ok();
            let label = crate::projection::props::literal(&plan, *field, exact_kernel_style::PropId::AccessibilityLabel)
                .map(|l| format!("{l:?}"));
            words.push(property);
            for t in [&a, &b, &c] {
                words.extend(address_text(&mut text, t));
            }
            match &range {
                Some(r) => {
                    words.extend(address_text(&mut text, &r.file));
                    words.extend([r.line as u32, r.column as u32, 1]);
                }
                None => words.extend([0, 0, 0, 0, 0]),
            }
            match &label {
                Some(l) => {
                    words.extend(address_text(&mut text, l));
                    words.push(1);
                }
                None => words.extend([0, 0, 0]),
            }
            words.push(*field as u32);
        }
        let messages: Vec<&str> = findings.iter().map(|f| f.message.as_str()).collect();
        let hints: Vec<&str> = findings.iter().flat_map(|f| f.fixes.iter().map(|x| x.title.as_str())).collect();
        println!(
            "{}",
            json!({"op":"findings","name":format!("address case {i}"),"leaks":rows,"words":words,"text":text,"want":messages,"hints":hints})
        );
    }
}

#[derive(Default, Clone)]
struct PayloadLog {
    credential: Vec<bool>,
    fields: Vec<Vec<usize>>,
    seeds: Vec<Vec<(usize, Vec<(usize, usize)>)>>,
    requests: Vec<[u32; 6]>,
}

thread_local! {
    static PAYLOADS: std::cell::RefCell<PayloadLog> = std::cell::RefCell::new(PayloadLog::default());
}

pub(crate) fn payload_credential(answer: bool) {
    PAYLOADS.with(|p| p.borrow_mut().credential.push(answer));
}

pub(crate) fn payload_fields(fields: &[usize]) {
    PAYLOADS.with(|p| p.borrow_mut().fields.push(fields.to_vec()));
}

pub(crate) fn payload_seeds(seeds: &[(usize, Vec<(usize, usize)>)]) {
    PAYLOADS.with(|p| p.borrow_mut().seeds.push(seeds.to_vec()));
}

pub(crate) fn payload_request(request: [u32; 6]) {
    PAYLOADS.with(|p| p.borrow_mut().requests.push(request));
}

// One address_payloads row: the plan tables web_address_seeds and
// web_address_attach read, and what the Rust pass recorded while
// visit_writes::addresses ran once.
fn payload_row(compiled: &exact_plan::Plan, name: &str) {
    use exact_plan::{EventKind, NodesId};
    PAYLOADS.with(|p| *p.borrow_mut() = PayloadLog::default());
    let result = crate::visit_writes::addresses(compiled);
    let log = PAYLOADS.with(|p| p.borrow().clone());
    let plan = crate::plan::Plan::new(compiled);
    let none = u32::MAX;
    let opt = |x: Option<u32>| x.unwrap_or(none);
    let mut events = Vec::new();
    for (i, kind) in EventKind::ALL.iter().enumerate() {
        assert_eq!(*kind as usize, i);
        match crate::events::disposition(*kind) {
            crate::events::Disposition::Lowered(row) => events.extend([1, row.carried as u32]),
            _ => events.extend([0, 0]),
        }
    }
    let mut handlers = Vec::new();
    for h in plan.handlers.iter() {
        handlers.extend([h.event as u32, h.action.0, h.args.len]);
    }
    let actions: Vec<u32> = plan.actions.iter().map(|a| a.params.len).collect();
    let credential = log.credential.first().copied();
    let Some(fields) = log.fields.first() else {
        println!("{}", json!({"op":"credential","name":name,"handlers":handlers,"actions":actions,"events":events,"want":credential}));
        return;
    };
    let mut nodes = Vec::new();
    for (i, n) in plan.nodes.iter().enumerate() {
        let id = NodesId(i as u32);
        let windowed = crate::list_window::pitch(&plan, id).is_some_and(|w| w.scroll) as u32;
        let region = plan.regions_at(Some(id), n.arm).next().map(|(r, _)| r as u32);
        nodes.extend([opt(n.parent.map(|p| p.0)), opt(n.arm.map(|a| a.0)), n.node_type as u32,
            n.bindings.start, n.bindings.len, n.handlers.start, n.handlers.len, windowed, opt(region)]);
    }
    let arms: Vec<u32> = plan.arms.iter().map(|a| a.region.0).collect();
    let mut regions = Vec::new();
    for r in plan.regions.iter() {
        regions.extend([opt(r.parent.map(|p| p.0)), opt(r.arm.map(|a| a.0)), r.arms.start]);
    }
    let mut bindings = Vec::new();
    for i in 0..plan.bindings.len() {
        let b = plan.binding(exact_plan::BindingsId(i as u32));
        let kind = if b.kind == exact_plan::BindingKind::Prop { 0 } else { 1 };
        bindings.extend([kind, b.id as u32, b.expr.offset, b.expr.len]);
    }
    let mut text = Vec::new();
    let mut strs = Vec::new();
    for s in plan.strings.iter() {
        strs.extend(address_text(&mut text, s));
    }
    let inputs: Vec<u32> = plan.facts.route_inputs.iter().map(|&i| i as u32).collect();
    let mut seeds = Vec::new();
    for (site, pairs) in log.seeds.first().into_iter().flatten() {
        seeds.extend([*site as u32, pairs.len() as u32]);
        for (a, p) in pairs {
            seeds.extend([*a as u32, *p as u32]);
        }
    }
    let requests: Vec<u32> = log.requests.iter().flatten().copied().collect();
    let attached = log.seeds.first().is_some_and(|s| !s.is_empty());
    let error = result.err().unwrap_or_default();
    println!(
        "{}",
        json!({"op":"payloads","name":name,"nodes":nodes,"arms":arms,"regions":regions,"bindings":bindings,
        "handlers":handlers,"actions":actions,"events":events,"inputs":inputs,"strs":strs,"code":compiled.code.to_vec(),
        "text":text,"credential":credential,"fields":fields,"seeds":seeds,"attached":attached,"requests":requests,"error":error})
    );
}

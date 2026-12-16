include!("params.rs");

fn parameter_cases() {
    use exact_core_eval::{check_value, ValueError};
    let source = r#"type Item = {
  checked: bool,
  score: number?,
  label: string,
}
component App:
  state visible = false
  action count(cpCount: number):
    visible = true
  action items(cpItems: Item[]):
    visible = false
  action word(cpWord: string):
    visible = true
  action flag(cpFlag: bool):
    visible = false
  view:
    text "ok"
"#;
    let p = contract::compile(source).unwrap();
    let mut s = launch("param_session", &p, 0., true).unwrap();
    let schema = ParamSchema::new(&p);
    let mut facts = schema.rows.clone();
    facts.extend_from_slice(&schema.fields);
    let table = facts.iter().map(|&word| word as u64).collect::<Vec<_>>();
    let item = |score| Value::record(vec![Value::Bool(true), score, Value::str("café")]);
    let num = Value::Number;
    let cases = [
        vec![num(-0.), num(42.), num(f64::NAN), num(f64::INFINITY), Value::NONE, Value::Bool(false)],
        vec![Value::list(vec![]), Value::list(vec![item(Value::some(num(5.))),item(Value::NONE)]),
             Value::list(vec![item(Value::some(num(f64::NEG_INFINITY)))]),
             Value::list(vec![item(num(5.))]), Value::list(vec![Value::record(vec![])]),
             Value::list(vec![item(Value::some(num(f64::NAN))), Value::Unit]), Value::Unit],
        vec![Value::str(""), Value::str("café 🐾"), Value::Unit, Value::NONE],
        vec![Value::Bool(true), Value::Bool(false), num(0.), Value::NONE],
    ];
    for (i, values) in cases.into_iter().enumerate() {
        let row = &p.actions[i];
        let param = p.param(row.params.iter().next().unwrap());
        let name = p.str(param.name);
        for value in values {
            for capture in [false, true] {
                let key = if capture { format!("@{name}") } else { name.to_owned() };
                let expected = check_value(&p, param.ty, &value, capture);
                if !capture {
                    let result = s.action(ActionsId(i as u32), std::slice::from_ref(&value));
                    match (&expected, result) {
                        (Ok(()), Ok(())) => (),
                        (Err(ValueError::Type), Err(ActionError::ArgumentType { action, param })) => {
                            assert_eq!(action, p.str(row.name));
                            assert_eq!(param, name);
                        }
                        (Err(ValueError::NonFinite), Err(ActionError::NonFiniteValue { name: field })) => {
                            assert_eq!(field, name);
                        }
                        (_, got) => panic!("parameter mismatch for {name} and {value:?}, got {got:?}"),
                    }
                }
                let status = match expected {
                    Ok(()) => 0,
                    Err(ValueError::Type) => 1,
                    Err(ValueError::NonFinite) => 2,
                    Err(ValueError::StringTooLong) => 3,
                };
                if !capture {
                    for kind in 1..=3 {
                        let outcome = match kind {
                            1 => status,
                            2 if value.conforms(&p, param.ty) => 0,
                            2 if value.typed(&p, param.ty) => 2,
                            2 => 1,
                            3 if value.conforms(&p, param.ty) => 0,
                            _ => 4,
                        };
                        let mut visits = 0;
                        if kind == 3 {
                            let ty = p.type_(param.ty);
                            if let (exact_plan::TypeKind::List, Value::List(items), Some(elem)) =
                                (ty.kind, &value, ty.elem)
                            {
                                if p.list_length_violation(param.ty, items.len()).is_none() {
                                    for item in items.iter() {
                                        visits += 1;
                                        if !item.conforms(&p, elem) { break; }
                                    }
                                }
                            }
                        }
                        let mut bytes = value.to_bytes();
                        let len = bytes.len() as u64;
                        bytes.extend_from_slice(&schema.names);
                        record_bytes("candidate_values", 75, &bytes, &table, &[
                            param.ty.0 as u64, schema.rows.len() as u64, 0, len, kind,
                        ], 0, &[outcome, visits]);
                    }
                }
                let mut bytes = key.as_bytes().to_vec();
                let raw = value.to_bytes();
                bytes.extend_from_slice(&raw);
                bytes.extend_from_slice(&schema.names);
                record_bytes("param_values", 70, &bytes, &table, &[
                    param.ty.0 as u64, schema.rows.len() as u64, key.len() as u64,
                    raw.len() as u64,
                ], 0, &[status]);
            }
        }
    }
}

fn candidate_turns() {
    let source = r#"component App:
  state kept = 5
  state other = 1
  resource result = read() as shape number
  view:
    text kept.toString()
"#;
    let p = contract::compile(source).unwrap();
    let mut s = launch("candidate_turns", &p, 0., true).unwrap();
    let first = s.take_revision().unwrap();
    s.acknowledge(first.epoch).unwrap();
    let call = s.take_calls().pop().unwrap();
    let id = exact_plan::SlotsId(0);
    let other = exact_plan::SlotsId(1);
    for value in [Value::Bool(true), Value::NONE, Value::Number(f64::NAN), Value::Number(f64::INFINITY)] {
        let got = s.write_slots(vec![(id, Value::Number(12.)), (other, value.clone())], vec![]);
        match got {
            Err(ActionError::SlotType { slot }) if !matches!(value, Value::Number(_)) => assert_eq!(slot, "other"),
            Err(ActionError::NonFiniteValue { name }) if matches!(value, Value::Number(_)) => assert_eq!(name, "other"),
            x => panic!("write result {x:?} for {value:?}"),
        }
        assert_eq!(s.slot(id), Some(&Value::Number(5.)));
        assert_eq!(s.slot(other), Some(&Value::Number(1.)));
        let reply = s.settle_work(call.capability, Some(value));
        assert!(matches!(reply, Err(ActionError::Core(exact_core::CoreVerdict::Door(
            exact_core::door::DoorVerdict::WrongClass)))), "reply {reply:?}");
    }
    s.settle_work(call.capability, Some(Value::Number(9.))).unwrap();
    assert_eq!(s.resource_value(0), Some(&Value::Number(9.)));
}

mod mutation_step;
mod candidate_stage;
mod precommit;
mod guard_view;
mod design_site;
mod design_turn;
mod carry_slot;
mod boot_step;
mod font_store;
mod resize_reply;
mod split_store;
mod layout_step;
mod event_step;
mod region_position;
mod pane_props;
mod snapshot_step;
mod failure_step;
mod book_step;
mod read_step;
mod observer_step;
mod encode_step;
mod hook_step;
mod design_scan;
mod batch_step;
mod header_step;
mod resource_step;
mod setup_step;
mod rootderive_step;
mod modal_step;
mod seed_step;
mod sourcegate_step;
mod router_step;
mod bootfinish_step;
mod attach_step;
mod publish_step;
mod fieldboot_step;
mod regboot_step;
mod program_step;
mod init_step;
use design_turn::field;
use exact_core_plan::lists;
mod route_gate;

fn fold_cases() {
    mutation_step::cases();
    candidate_stage::cases();
    precommit::cases();
    guard_view::cases();
    design_site::cases();
    design_turn::cases();
    carry_slot::cases();
    boot_step::cases();
    font_store::cases();
    resize_reply::cases();
    split_store::cases();
    layout_step::cases();
    event_step::cases();
    region_position::cases();
    pane_props::cases();
    snapshot_step::cases();
    failure_step::cases();
    book_step::cases();
    read_step::cases();
    observer_step::cases();
    encode_step::cases();
    hook_step::cases();
    design_scan::cases();
    batch_step::cases();
    header_step::cases();
    init_step::cases();
    program_step::cases();
    regboot_step::cases();
    fieldboot_step::cases();
    publish_step::cases();
    attach_step::cases();
    bootfinish_step::cases();
    router_step::cases();
    sourcegate_step::cases();
    seed_step::cases();
    modal_step::cases();
    rootderive_step::cases();
    setup_step::cases();
    resource_step::cases();
    route_gate::cases();
    let source = r#"component App:
  state first = 5
  state second = 1
  state third = 0
  view:
    text first.toString()
"#;
    let p = contract::compile(source).unwrap();
    let trace = "fold_turns";
    let mut s = launch(trace, &p, 0., true).unwrap();
    let id = exact_plan::SlotsId;
    for batch in [&[2,0,1,2,0,1,0,2][..], &[0,0,0], &[2,1], &[0], &[], &[2,1,2,1]] {
        if let Some(rev) = s.take_revision() { s.acknowledge(rev.epoch).unwrap(); }
        let mut map = std::collections::BTreeMap::new();
        let mut writes = Vec::new();
        for (i, &slot) in batch.iter().enumerate() {
            map.insert(slot, i);
            writes.push((id(slot), Value::Number(12. + i as f64)));
        }
        let loan = batch.iter().map(|&x| x as u64).collect::<Vec<_>>();
        s.write_slots(writes, vec![]).unwrap();
        let mut result = vec![map.len() as u64];
        for (&slot, &i) in &map {
            assert_eq!(s.slot(id(slot)), Some(&Value::Number(12. + i as f64)));
            result.push(i as u64);
        }
        record(trace, 76, "", &loan, &[0], 0, &result);
        for router in [0, 1, 2, 3] {
            let at = map.keys().position(|&i| i == router).map_or(0, |i| i as u64 + 1);
            result[0] = (at << 32) | map.len() as u64;
            record(trace, 76, "", &loan, &[router as u64 + 1], 0, &result);
        }
    }
}

include!("spent.rs");

fn spend_cases() {
    for failed in [false, true] {
        for landed in [false, true] {
            for verdict in 0..=2 {
                let out = original_spend(failed, landed, verdict);
                record("spent", 77, "", &[], &[failed as u64, landed as u64, verdict], 0, &[out]);
            }
        }
    }
}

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

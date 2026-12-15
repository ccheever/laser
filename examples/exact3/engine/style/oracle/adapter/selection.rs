use super::*;
use exact_plan::{Code, Value};

fn code(v: &Json) -> Result<Code, String> {
    let s = v.to_string();
    let mut buf = vec![0; s.len()];
    let mut tape = vec![0; 4 * s.len() + 4];
    let mut pair = [0; 2];
    if ffi::es_parse(s.as_bytes(), &mut buf, &mut tape).unwrap() == 0
        || !ffi::es_code(&buf, &tape, 4, &mut pair).unwrap()
    {
        return Err("invalid declaration selection code".into());
    }
    Ok(Code {
        offset: pair[0],
        len: pair[1],
    })
}
pub(super) fn resolve(
    snapshot: &DevStyleSnapshot,
    node: Node,
    key: u64,
    table: &SelectionTable,
) -> Result<Option<SelectedDeclaration>, String> {
    let Some(record) = table.selection(key) else {
        return Ok(None);
    };
    let program = table
        .selection_program()?
        .ok_or("missing development selection program")?;
    let eval = |v: &Json| snapshot.eval_at(node, &program, code(v)?);
    let candidates: Vec<StyleRange> =
        serde_json::from_value(record["candidates"].clone()).map_err(|e| e.to_string())?;
    let mut value = eval(&record["winner"])?;
    let len = |v: &Json| v.as_array().map_or(u32::MAX, |xs| xs.len() as u32);
    let mut state = [0; 3];
    let mut inputs = vec![];
    let mut pending: Option<&Json> = None;
    loop {
        let tag = match value {
            Value::Option(None) => 0,
            Value::Number(_) => 1,
            Value::Bool(false) => 2,
            Value::Bool(true) => 3,
            _ => 4,
        };
        let action = ffi::es_resolve(
            &mut state,
            candidates.len() as _,
            len(&record["guards"]),
            len(&record["inputs"]),
            tag,
            value.as_number().unwrap_or_default(),
        )
        .unwrap();
        if action == 8 {
            return Err("selection condition is not boolean".into());
        }
        if let Some(input) = pending.take() {
            let reads = SelectionTable::selection_reads(&program, code(&input["code"])?)?;
            let value = value.as_bool().unwrap();
            inputs.push(match input["name"].as_str() {
                Some(name) => SelectionInput::State {
                    name: name.into(),
                    value,
                    reads,
                },
                None => SelectionInput::Condition { value, reads },
            })
        }
        let i = state[2] as usize;
        value = match action {
            0 => {
                return Ok(Some(SelectedDeclaration {
                    candidates,
                    winner: (state[1] != u32::MAX).then_some(state[1] as usize),
                    inputs,
                }))
            }
            1 => eval(&record["guards"][i])?,
            2 => {
                let input = &record["inputs"][i];
                pending = Some(input);
                eval(&input["code"])?
            }
            3 => return Err("invalid winning declaration; rebuild development sites".into()),
            4 => return Err("missing declaration guards; rebuild development sites".into()),
            5 => return Err("declaration guard is not boolean".into()),
            6 => {
                return Err(
                    "losing declaration claimed as winner; rebuild development sites".into(),
                )
            }
            _ => return Err("missing selection inputs".into()),
        };
    }
}

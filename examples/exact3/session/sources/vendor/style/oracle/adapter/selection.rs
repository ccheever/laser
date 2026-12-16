use super::*;
use exact_plan::{Code, Value};
pub(super) fn resolve(
    snapshot: &DevStyleSnapshot,
    node: Node,
    key: u64,
    table: &SelectionTable,
) -> Result<Option<SelectedDeclaration>, String> {
    let t = &table.2;
    let mut state = [0; 9];
    let step =
        |s: &mut [u32], event, number| ffi::es_select(&t.buf, &t.t, key, s, event, number).unwrap();
    if step(&mut state, 10, 0.0) == 10 {
        return Ok(None);
    }
    let program = table.selection_program();
    let event = ffi::es_completion(matches!(program, Ok(Some(_))), program.is_err()).unwrap();
    let program = match event {
        11 => program.unwrap().unwrap(),
        18 => return Err(program.err().unwrap()),
        _ => return Err(selection_error(event)),
    };
    let candidates = t.ranges(state[4])?;
    let mut inputs = vec![];
    let mut action = step(&mut state, event, 0.0);
    loop {
        match action {
            0 => {
                return Ok(Some(SelectedDeclaration {
                    candidates,
                    winner: (state[1] != u32::MAX).then_some(state[1] as usize),
                    inputs,
                }))
            }
            1 | 2 | 12 => {
                let code = Code {
                    offset: state[5],
                    len: state[6],
                };
                let value = snapshot.eval_at(node, &program, code)?;
                let event = match value {
                    Value::Option(None) => 0,
                    Value::Number(_) => 1,
                    Value::Bool(false) => 2,
                    Value::Bool(true) => 3,
                    _ => 4,
                };
                action = step(&mut state, event, value.as_number().unwrap_or_default());
            }
            13..=16 => {
                let code = Code {
                    offset: state[5],
                    len: state[6],
                };
                let reads = SelectionTable::selection_reads(&program, code)?;
                let value = matches!(action, 14 | 16);
                inputs.push(match action {
                    13 | 14 => SelectionInput::Condition { value, reads },
                    _ => SelectionInput::State {
                        name: t.string(state[7]),
                        value,
                        reads,
                    },
                });
                action = step(&mut state, 13, 0.0);
            }
            code => return Err(selection_error(code)),
        }
    }
}
fn selection_error(code: u32) -> String {
    let mut dst = vec![0; 96];
    let n = ffi::es_selection_error(code, &mut dst).unwrap();
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

#[test]
fn refusal_through_selection() {
    assert_eq!(selection_error(17), "missing development selection program");
    assert_eq!(selection_error(5), "declaration guard is not boolean");
}

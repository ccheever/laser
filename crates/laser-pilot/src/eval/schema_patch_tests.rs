use super::*;
use crate::{eval::program::Program, sched::Scheduler, world::World};
use laser_core::{FileId, diag::Diagnostics};
use std::sync::Arc;

#[test]
fn patch_codec_distinguishes_omission_null_set_and_rejects_unknown_members() {
    let mut diagnostics = Diagnostics::new();
    let (file, _) = laser_syntax::parse_file(
        FileId(0),
        "value type Edit = { title: string, note: Option<string> }",
        0,
        &mut diagnostics,
    );
    let mut tables = laser_sema::check_package(std::slice::from_ref(&file), &mut diagnostics);
    assert!(!diagnostics.has_errors(), "{:?}", diagnostics.items);
    let edit = tables
        .defs
        .iter()
        .position(|d| d.name == "Edit")
        .map(|i| DefId(i as u32))
        .unwrap();
    let patch = tables
        .defs
        .iter()
        .position(|d| d.name == "Patch")
        .map(|i| DefId(i as u32))
        .unwrap();
    // LANE-STUB: model the generated Patch<F> field types until the checker
    // lane supplies them from the actual patch declaration.
    for (_, ty) in tables.fields.get_mut(&edit).unwrap() {
        *ty = Ty::Adt {
            def: patch,
            args: vec![ty.clone()],
        };
    }
    let mut program = Program::new(&[file], &tables);
    program.patches.insert(edit);
    let program = Arc::new(program);
    let mut scheduler = Scheduler::new(World::default());
    let root = scheduler
        .spawn_root(Box::new(move |cx| {
            let mut evaluator = Evaluator::new(program, cx);
            evaluator.schema_types.push(Ty::Adt {
                def: edit,
                args: vec![],
            });
            for (text, expected, expected_note) in [
                ("{}", "{}", None),
                ("{\"note\":null}", "{\"note\":null}", Some(false)),
                (
                    "{\"note\":\"present\",\"title\":\"new\"}",
                    "{\"title\":\"new\",\"note\":\"present\"}",
                    Some(true),
                ),
            ] {
                let value = codec(
                    &mut evaluator,
                    "json.decode",
                    vec![Value::Bytes(text.as_bytes().into()), limits()],
                )?;
                let Value::Enum {
                    variant: 0,
                    mut payload,
                    ..
                } = value
                else {
                    panic!("decode {text}: {value:?}");
                };
                let record = payload.remove(0);
                let Value::Record { fields, .. } = &record else {
                    panic!("record");
                };
                let Value::Enum {
                    def: PATCH,
                    variant,
                    payload,
                } = &fields[1].1
                else {
                    panic!("Patch");
                };
                assert_eq!(*variant, usize::from(expected_note.is_some()));
                if let Some(some) = expected_note {
                    let Value::Enum {
                        def: OPTION,
                        variant,
                        ..
                    } = payload[0]
                    else {
                        panic!("Option");
                    };
                    assert_eq!(variant, usize::from(some));
                }
                let value = codec(&mut evaluator, "json.to_value", vec![record])?;
                assert_eq!(json::print(evaluator.cx.world(), &value)?, expected);
            }
            for text in [
                "{\"unknown\":1}",
                "{\"title\":null}",
                "{\"title\":1}",
                "{\"title\":\"a\",\"title\":\"b\"}",
            ] {
                assert!(
                    codec(
                        &mut evaluator,
                        "json.decode",
                        vec![Value::Bytes(text.as_bytes().into()), limits()]
                    )?
                    .is_err(),
                    "{text}"
                );
            }
            Ok(Value::Unit)
        }))
        .unwrap();
    scheduler.run_until_idle().unwrap();
    assert!(
        matches!(scheduler.result(root), Some(Ok(_))),
        "{:?}",
        scheduler.result(root)
    );
}
fn limits() -> Value {
    Value::Record {
        def: LIMITS,
        fields: vec![
            ("max_bytes".into(), Value::size(4096)),
            ("max_depth".into(), Value::size(128)),
            ("max_work".into(), Value::size(8 << 20)),
        ],
    }
}
fn codec(
    evaluator: &mut Evaluator<'_>,
    name: &str,
    args: Vec<Value>,
) -> crate::fault::RuntimeResult<Value> {
    let mark = evaluator.temp_len();
    evaluator.temp_push(Value::Tuple(args));
    let result = evaluator.json_intrinsic(name, mark);
    evaluator.temp_truncate(mark);
    crate::eval::finish(result)
}

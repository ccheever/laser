use super::*;
use crate::{eval::program::Program, sched::Scheduler, world::World};
use laser_sema::Tables;
use std::collections::BTreeSet;
use std::sync::Arc;

#[test]
fn every_prelude_intrinsic_has_a_dispatch_path() {
    let source = include_str!("../../../../std/prelude.lsr");
    let mut names: BTreeSet<String> = source
        .split("#[intrinsic(\"")
        .skip(1)
        .map(|s| s.split('"').next().unwrap().to_owned())
        .collect();
    // These names are specified for the checker integration but absent from this prelude snapshot.
    names.extend(
        [
            "view.len",
            "view.is_empty",
            "view.get",
            "view.to_list",
            "view.to_bytes",
            "int.try_from",
            "resource.handle",
        ]
        .map(str::to_owned),
    );
    assert!(names.len() > 90);
    for name in names {
        let expected = name.clone();
        let program = Arc::new(Program::new(&[], &Tables::default()));
        let mut scheduler = Scheduler::new(World::default());
        let task = scheduler
            .spawn_root(Box::new(move |cx| {
                let mut evaluator = Evaluator::new(program, cx);
                // Typed codecs require the checked instantiation in addition to dispatch.
                evaluator
                    .schema_types
                    .push(laser_sema::Ty::Int(laser_sema::types::IntKind::I53));
                let args = arguments(&mut evaluator, &name);
                match evaluator.intrinsic(&name, args) {
                    Ok(value) => Ok(value),
                    Err(Flow::Trap(trap)) => Err(trap),
                    Err(flow) => panic!("unexpected flow: {flow:?}"),
                }
            }))
            .unwrap();
        scheduler.run_until_idle().unwrap();
        if let Some(Err(trap)) = scheduler.result(task) {
            assert_ne!(trap.code, "E_UNSUPPORTED", "{expected}: {}", trap.message);
        } else {
            assert!(scheduler.result(task).is_some(), "{expected} stalled");
        }
    }
}

fn arguments(evaluator: &mut Evaluator<'_>, name: &str) -> Vec<Value> {
    let task = evaluator.cx.task;
    let world = evaluator.cx.world_mut();
    world.fresh_caps(false);
    let n = || Value::int(1);
    let s = || Value::string("1");
    let bytes = || Value::Bytes(vec![49].into());
    let list = || Value::List((vec![n(), n()]).into());
    let (prefix, method) = name.split_once('.').unwrap_or((name, ""));
    match prefix {
        "list" => match method {
            "map" | "filter" | "any" | "all" => vec![
                list(),
                Value::Function {
                    name: "int.abs".into(),
                    def: None,
                },
            ],
            "join" => vec![Value::List((vec![s()]).into()), s()],
            "extend" => vec![list(), list()],
            _ => vec![list(), n(), n()],
        },
        "hashmap" => vec![Value::HashMap(vec![]), n(), n()],
        "hashset" => vec![Value::HashSet(vec![]), n()],
        "map" => vec![Value::Map(vec![(n(), n())]), n(), n()],
        "set" => vec![Value::Set(vec![n()]), n()],
        "option" => vec![Value::some(n()), n()],
        "result" => vec![Value::ok(n())],
        "frozen" => vec![world.heap.frozen(list())],
        "box" | "promote" => vec![n()],
        "region" => {
            let region = world.region_enter(task);
            vec![Value::Region(region), n()]
        }
        "scope" | "scope_handle" | "handle" | "resource" => {
            let r = world.open_resource(task, DefId(0), vec![], true);
            let future = Value::Future(world.heap.alloc(Payload::Future(Some(FutureKind::Yield))));
            vec![
                if prefix == "scope_handle" || prefix == "handle" {
                    Value::Handle(r)
                } else {
                    Value::Resource(r)
                },
                future,
            ]
        }
        "task" => vec![Value::Task(world.schedule.tasks[&task].resource)],
        "clock" => vec![
            Value::Cap(CapRef {
                set: 0,
                kind: CapKind::Clock,
            }),
            n(),
        ],
        "net" => vec![
            Value::Cap(CapRef {
                set: 0,
                kind: CapKind::Net,
            }),
            n(),
            bytes(),
        ],
        "console" => vec![
            Value::Cap(CapRef {
                set: 0,
                kind: CapKind::Console,
            }),
            s(),
        ],
        "string" => match method {
            "from_utf8" => vec![bytes()],
            "repeat" => vec![s(), n()],
            "slice" => vec![s(), n(), n()],
            _ => vec![s(), s()],
        },
        "bytes" => match method {
            "from_list" => vec![list()],
            "concat" => vec![bytes(), bytes()],
            _ => vec![bytes(), n(), n()],
        },
        "view" => vec![list(), n()],
        "int" => vec![n(), n()],
        "float" if method == "to_fixed" => vec![Value::Float(1.0), n()],
        "float" => vec![Value::Float(1.0), Value::Float(2.0), Value::Float(3.0)],
        "trace" if method == "census" => vec![s()],
        "trace" => vec![n(), s()],
        _ => vec![],
    }
}

mod capabilities;
mod collections;
mod filesystem;
pub(crate) mod host_read;
pub(crate) mod json;
pub(crate) mod read_file;
mod text;
mod views;

use crate::{
    fault::{RuntimeResult, Trap},
    heap::{FutureKind, Payload},
    numbers,
    place::Place,
    trace::redacted,
    value::*,
    world::World,
};

// Mutators that change their receiver only after their last fallible step,
// so Pilot can move the receiver out of its place for the call.
pub fn in_place(name: &str) -> bool {
    matches!(
        name,
        "list.push"
            | "list.pop"
            | "list.insert"
            | "list.remove"
            | "list.clear"
            | "list.extend"
            | "list.reverse"
            | "hashmap.insert"
            | "hashmap.remove"
            | "hashmap.clear"
            | "hashset.insert"
            | "hashset.remove"
            | "map.insert"
            | "map.remove"
            | "map.clear"
            | "set.insert"
            | "set.remove"
    )
}
// Readers that touch no heap state besides their receiver, so Pilot can lend
// the receiver out of its place for the call and return it unchanged.
pub fn reads_in_place(name: &str) -> bool {
    matches!(
        name,
        "list.len"
            | "list.is_empty"
            | "list.get"
            | "list.first"
            | "list.last"
            | "view.len"
            | "view.is_empty"
            | "view.get"
    )
}
pub fn mutates(name: &str) -> bool {
    matches!(
        name,
        "read_file.read_line_into"
            | "list.push"
            | "list.pop"
            | "list.insert"
            | "list.remove"
            | "list.clear"
            | "list.extend"
            | "list.reverse"
            | "list.sort"
            | "list.sort_by"
            | "json.print"
            | "json.encode"
            | "hashmap.insert"
            | "hashmap.remove"
            | "hashmap.clear"
            | "hashset.insert"
            | "hashset.remove"
            | "map.insert"
            | "map.remove"
            | "map.clear"
            | "set.insert"
            | "set.remove"
            | "cursor.take"
    )
}

pub fn invoke(
    world: &mut World,
    task: TaskId,
    name: &str,
    args: &mut [Value],
) -> RuntimeResult<Value> {
    if name.starts_with("json.") || name.starts_with("number.") {
        return json::invoke(world, name, args);
    }
    if name.starts_with("read_file.") {
        return read_file::invoke(world, task, name, args);
    }
    if name.starts_with("fs.") || name.starts_with("dir.") {
        return filesystem::invoke(world, task, name, args);
    }
    if name.starts_with("random.")
        || name.starts_with("env.")
        || name.starts_with("args.")
        || name.starts_with("http.")
        || name.starts_with("unresolved.")
        || name.starts_with("resolver.")
        || name.starts_with("timer.")
        || matches!(
            name,
            "net.https_origin"
                | "net.lose_acknowledgement"
                | "net.resolve_as"
                | "clock.timer"
                | "scope.deadline"
                | "scope.drain"
                | "scope.run_until_cancelled"
        )
    {
        return capabilities::invoke(world, task, name, args);
    }
    if name.starts_with("view.") {
        return views::invoke(name, args);
    }
    if name.starts_with("list.")
        || name.starts_with("map.")
        || name.starts_with("set.")
        || name.starts_with("hashmap.")
        || name.starts_with("hashset.")
    {
        return collections::invoke(&world.heap, name, args);
    }
    if name.starts_with("string.") || name.starts_with("bytes.") {
        return text::invoke(name, args);
    }
    if let Some(method) = name.strip_prefix("int.") {
        return numbers::intrinsic(method, args);
    }
    if let Some(method) = name.strip_prefix("float.") {
        return float(method, args);
    }
    match name {
        "patch.is_set" => Ok(Value::Bool(enum_parts(arg(args, 0)?)?.1 == 1)),
        "patch.apply" => {
            let (_, tag, payload) = enum_parts(arg(args, 0)?)?;
            Ok(if tag == 0 {
                arg(args, 1)?.clone()
            } else {
                arg(payload, 0)?.clone()
            })
        }
        "option.is_some" => Ok(Value::Bool(enum_parts(arg(args, 0)?)?.1 == 1)),
        "option.is_none" => Ok(Value::Bool(enum_parts(arg(args, 0)?)?.1 == 0)),
        "option.unwrap" => {
            let (_, tag, payload) = enum_parts(arg(args, 0)?)?;
            if tag == 0 {
                Err(Trap::new("E_UNWRAP_NONE", "unwrap on None"))
            } else {
                payload
                    .first()
                    .cloned()
                    .ok_or_else(|| Trap::type_error("Some payload"))
            }
        }
        "option.unwrap_or" => {
            let (_, tag, payload) = enum_parts(arg(args, 0)?)?;
            Ok(if tag == 0 {
                arg(args, 1)?.clone()
            } else {
                payload[0].clone()
            })
        }
        "option.ok_or" => {
            let (_, tag, payload) = enum_parts(arg(args, 0)?)?;
            Ok(if tag == 0 {
                Value::err(arg(args, 1)?.clone())
            } else {
                Value::ok(payload[0].clone())
            })
        }
        "result.is_ok" => Ok(Value::Bool(enum_parts(arg(args, 0)?)?.1 == 0)),
        "result.is_err" => Ok(Value::Bool(enum_parts(arg(args, 0)?)?.1 == 1)),
        "result.unwrap" => {
            let (_, tag, payload) = enum_parts(arg(args, 0)?)?;
            if tag == 1 {
                Err(Trap::new(
                    "E_UNWRAP_ERR",
                    payload.first().map(Value::display).unwrap_or_default(),
                ))
            } else {
                payload
                    .first()
                    .cloned()
                    .ok_or_else(|| Trap::type_error("Ok payload"))
            }
        }
        "result.ok" | "result.err" => {
            let (_, tag, payload) = enum_parts(arg(args, 0)?)?;
            Ok(if (tag == 0) == (name == "result.ok") {
                Value::some(payload[0].clone())
            } else {
                Value::none()
            })
        }
        "frozen.new" => Ok(world.heap.frozen(arg(args, 0)?.clone())),
        "frozen.list_get" => {
            let Value::Frozen(r) = arg(args, 0)? else {
                return Err(Trap::type_error("Frozen<List<T>>"));
            };
            let mut place = Place::root(*r);
            let len = world.heap.with_initialized(&place, |value| match value {
                Value::List(xs) => Ok(xs.len()),
                _ => Err(Trap::type_error("frozen list payload")),
            })?;
            place.readonly = true;
            Ok(Value::View {
                place: Box::new(place),
                start: 0,
                len,
            })
        }
        "frozen.get" | "frozen.clone_payload" => {
            let Value::Frozen(r) = arg(args, 0)? else {
                return Err(Trap::type_error("Frozen"));
            };
            world.heap.read(&Place::root(*r))
        }
        "box.new" => Ok(world
            .heap
            .object(BOX, vec![("value".into(), arg(args, 0)?.clone())])),
        "region.new" => {
            let Value::Region(r) = arg(args, 0)? else {
                return Err(Trap::type_error("Region"));
            };
            let v = arg(args, 1)?.clone();
            let bytes = world
                .regions
                .get_mut(r)
                .ok_or_else(|| Trap::new("E_REGION_ESCAPE", "region has ended"))?;
            *bytes += v.estimated_bytes();
            Ok(v)
        }
        "region.bytes" => {
            let Value::Region(r) = arg(args, 0)? else {
                return Err(Trap::type_error("Region"));
            };
            Ok(Value::size(*world.regions.get(r).ok_or_else(|| {
                Trap::new("E_REGION_ESCAPE", "region has ended")
            })?))
        }
        "promote" => Ok(promote(world, task, arg(args, 0)?.clone(), None)),
        "scope.new" => {
            let r = world.open_resource(
                task,
                world.type_def("Scope", laser_sema::DefId(u32::MAX - 10)),
                vec![],
                true,
            );
            Ok(Value::Resource(r))
        }
        "scope.handle" | "resource.handle" => Ok(Value::Handle(resource(arg(args, 0)?)?)),
        "handle.is_open" => Ok(Value::Bool(world.is_open(resource(arg(args, 0)?)?))),
        "scope.cancel" => {
            world.cancel_scope(task, resource(arg(args, 0)?)?)?;
            Ok(Value::Unit)
        }
        "task.cancel" => {
            let r = resource(arg(args, 0)?)?;
            let id = world
                .heap
                .resource(r)?
                .task
                .ok_or_else(|| Trap::type_error("Task"))?;
            world.cancel(task, id);
            Ok(Value::Unit)
        }
        "task.is_done" => {
            let r = resource(arg(args, 0)?)?;
            let id = world
                .heap
                .resource(r)?
                .task
                .ok_or_else(|| Trap::type_error("Task"))?;
            Ok(Value::Bool(matches!(
                world.schedule.tasks[&id].state,
                crate::sched::TaskState::Done(_)
            )))
        }
        "task.join" => {
            let r = resource(arg(args, 0)?)?;
            let id = world
                .heap
                .resource(r)?
                .task
                .ok_or_else(|| Trap::type_error("Task"))?;
            world.schedule.tasks.get_mut(&id).unwrap().join_pending = true;
            Ok(future(
                world,
                FutureKind::Join {
                    task: id,
                    resource: r,
                },
            ))
        }
        "yield_now" => Ok(future(world, FutureKind::Yield)),
        "caps.fake" => {
            if !world.test_mode {
                return Err(Trap::new(
                    "E_FORGED_CAPABILITY",
                    "Caps.fake is only available in a test",
                ));
            }
            Ok(world.fresh_caps(false))
        }
        "clock.sleep" => {
            let cap = cap(arg(args, 0)?, CapKind::Clock)?;
            let ms = arg(args, 1)?.as_int()?;
            Ok(future(world, FutureKind::Sleep { cap, ms }))
        }
        "clock.now" | "clock.advance" | "net.respond" | "net.fail" | "net.pending"
        | "net.requests" | "console.print" | "console.output" => {
            capability(world, task, name, args)
        }
        "trace.census" | "trace_census" => {
            if !world.test_mode {
                return Err(Trap::unsupported("trace.census outside tests"));
            }
            world.trace_census(task, arg(args, 0)?.as_str()?);
            Ok(Value::Unit)
        }
        "trace.notify" | "trace_notify" => {
            if !world.test_mode {
                return Err(Trap::unsupported("trace.notify outside tests"));
            }
            let listener = arg(args, 0)?.as_int()?;
            let payload = arg(args, 1)?.as_str()?;
            world.trace.emit(
                task,
                "notify",
                [
                    ("listener", laser_core::Json::Number(listener as f64)),
                    ("payload", redacted(payload.as_bytes())),
                    (
                        "payload_digest",
                        redacted(payload.as_bytes())
                            .get("digest")
                            .cloned()
                            .unwrap_or(laser_core::Json::Null),
                    ),
                ],
            );
            Ok(Value::Unit)
        }
        "trace_value" | "trace.value" => {
            world
                .trace
                .emit(task, "value", [("value", world.snapshot(arg(args, 0)?, 0))]);
            Ok(Value::Unit)
        }
        "retention" => {
            let report = world.retention(arg(args, 0)?);
            world.trace.emit(task, "retention", [("report", report)]);
            Ok(Value::Unit)
        }
        // @ref LLP 0007#checker-policy-decisions-taken-during-integration--2026-10-21 — P3 copies handles without reading reserved object payloads
        "derive.clone" => Ok(arg(args, 0)?.clone()),
        "derive.eq" => Ok(Value::Bool(world.heap.equal(arg(args, 0)?, arg(args, 1)?))),
        "derive.cmp" => Ok(Value::ordering(
            world.heap.compare(arg(args, 0)?, arg(args, 1)?)?,
        )),
        "derive.debug" | "derive.display" => Ok(Value::string(arg(args, 0)?.display())),
        "derive.hash" => Ok(Value::Int {
            kind: laser_sema::types::IntKind::U64,
            value: world.heap.structural_hash(arg(args, 0)?) as i128,
        }),
        "unreachable" => Err(Trap::new("E_UNREACHABLE", "unreachable code executed")),
        _ => Err(Trap::unsupported(format!("intrinsic {name}"))),
    }
}

pub(crate) fn promote(
    world: &mut World,
    task: TaskId,
    value: Value,
    from: Option<RegionId>,
) -> Value {
    world.trace.emit(
        task,
        "promote",
        [
            ("bytes", (value.estimated_bytes() as i64).into()),
            (
                "from",
                from.map(|r| (r as i64).into())
                    .unwrap_or(laser_core::Json::Null),
            ),
        ],
    );
    value
}

pub(crate) fn arg(args: &[Value], index: usize) -> RuntimeResult<&Value> {
    args.get(index)
        .ok_or_else(|| Trap::type_error("intrinsic argument"))
}
fn enum_parts(v: &Value) -> RuntimeResult<(laser_sema::DefId, usize, &[Value])> {
    if let Value::Enum {
        def,
        variant,
        payload,
    } = v
    {
        Ok((*def, *variant, payload))
    } else {
        Err(Trap::type_error("enum"))
    }
}
pub(crate) fn resource(v: &Value) -> RuntimeResult<ResRef> {
    match v {
        Value::Resource(r) | Value::Handle(r) | Value::Task(r) => Ok(*r),
        _ => Err(Trap::type_error("resource")),
    }
}
fn cap(v: &Value, kind: CapKind) -> RuntimeResult<CapRef> {
    if let Value::Cap(c) = v {
        if c.kind == kind {
            return Ok(*c);
        }
    }
    Err(Trap::type_error("capability"))
}
fn future(world: &mut World, kind: FutureKind) -> Value {
    Value::Future(world.heap.alloc(Payload::Future(Some(kind))))
}

fn capability(world: &mut World, task: TaskId, name: &str, args: &[Value]) -> RuntimeResult<Value> {
    let (prefix, method) = name.split_once('.').expect("capability intrinsic");
    let kind = match prefix {
        "clock" => CapKind::Clock,
        "net" => CapKind::Net,
        _ => CapKind::Console,
    };
    let cap = cap(arg(args, 0)?, kind)?;
    world.effect(task, cap, method, &args[1..]);
    if world.caps[cap.set].host_epoch.is_some() && !matches!(name, "clock.now" | "console.print") {
        return Err(Trap::unsupported("fake operation on a host capability"));
    }
    match name {
        "clock.now" => Ok(Value::int(world.clock_now(cap.set))),
        "clock.advance" => {
            world.advance(cap.set, arg(args, 1)?.as_int()?)?;
            Ok(Value::Unit)
        }
        "net.respond" => {
            let response = Value::Record {
                def: world.type_def("Response", RESPONSE),
                fields: vec![
                    ("status".into(), arg(args, 1)?.clone()),
                    ("body".into(), arg(args, 2)?.clone()),
                ],
            };
            let response = world.heap.frozen(response);
            world.respond(cap, Value::ok(response));
            Ok(Value::Unit)
        }
        "net.fail" => {
            world.respond(cap, Value::err(arg(args, 1)?.clone()));
            Ok(Value::Unit)
        }
        "net.pending" => Ok(Value::size(world.caps[cap.set].pending.len())),
        "net.requests" => {
            let requests = world.caps[cap.set].requests.clone();
            Ok(Value::List(
                requests.into_iter().map(|v| world.heap.frozen(v)).collect(),
            ))
        }
        "console.print" => {
            let s = arg(args, 1)?.as_str()?;
            // Buffered only: the CLI owns stdout and may hold its lock while
            // the task thread runs, so printing here from a task deadlocks.
            world.stdout.push_str(s);
            world.caps[cap.set].output.push(s.into());
            Ok(Value::Unit)
        }
        "console.output" => Ok(Value::List(
            world.caps[cap.set]
                .output
                .iter()
                .map(|s| Value::string(s.as_str()))
                .collect(),
        )),
        _ => Err(Trap::unsupported(name)),
    }
}

fn float(name: &str, args: &[Value]) -> RuntimeResult<Value> {
    let Value::Float(a) = arg(args, 0)? else {
        return Err(Trap::type_error("float"));
    };
    Ok(match name {
        "total_cmp" => {
            let Value::Float(b) = arg(args, 1)? else {
                return Err(Trap::type_error("float"));
            };
            Value::ordering(a.total_cmp(b))
        }
        "to_fixed" => {
            let places = arg(args, 1)?.as_index()?;
            if places > 1_000_000 {
                return Err(Trap::new(
                    "E_OVERFLOW",
                    "fixed precision exceeds Pilot output budget",
                ));
            }
            Value::string(format!("{a:.places$}"))
        }
        "fma" => {
            let (Value::Float(b), Value::Float(c)) = (arg(args, 1)?, arg(args, 2)?) else {
                return Err(Trap::type_error("float"));
            };
            Value::Float(a.mul_add(*b, *c))
        }
        "is_nan" => Value::Bool(a.is_nan()),
        "floor" => Value::Float(a.floor()),
        "ceil" => Value::Float(a.ceil()),
        "sqrt" => Value::Float(a.sqrt()),
        "to_string" => Value::string(a.to_string()),
        _ => return Err(Trap::unsupported(name)),
    })
}

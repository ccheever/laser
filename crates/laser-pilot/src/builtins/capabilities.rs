use super::{arg, cap, resource};
use crate::{
    fault::{RuntimeResult, Trap},
    value::*,
    world::World,
};
use std::io::Read;

pub(super) fn invoke(
    world: &mut World,
    task: TaskId,
    name: &str,
    args: &[Value],
) -> RuntimeResult<Value> {
    let (prefix, method) = name.split_once('.').unwrap();
    match prefix {
        "args" => {
            let c = cap(arg(args, 0)?, CapKind::Args)?;
            world.effect(task, c, method, &args[1..]);
            match method {
                "list" => Ok(Value::List(
                    world.caps[c.set]
                        .args
                        .iter()
                        .map(|a| {
                            a.to_str().map(Value::string).ok_or_else(|| {
                                Trap::new("E_CONVERSION_FAILED", "argument is not UTF-8")
                            })
                        })
                        .collect::<RuntimeResult<Vec<_>>>()?
                        .into(),
                )),
                "set_for_test" => {
                    fake_only(world.caps[c.set].host_epoch.is_some())?;
                    let Value::List(values) = arg(args, 1)? else {
                        return Err(Trap::type_error("List<string>"));
                    };
                    world.caps[c.set].args = values
                        .iter()
                        .map(|v| v.as_str().map(std::ffi::OsString::from))
                        .collect::<RuntimeResult<_>>()?;
                    Ok(Value::Unit)
                }
                _ => Err(Trap::unsupported(name)),
            }
        }
        "random" | "env" => {
            let c = cap(
                arg(args, 0)?,
                if prefix == "random" {
                    CapKind::Random
                } else {
                    CapKind::Env
                },
            )?;
            world.effect(task, c, method, &args[1..]);
            let host = world.caps[c.set].host_epoch.is_some();
            match method {
                "seed_for_test" => {
                    fake_only(host)?;
                    world.caps[c.set].random = arg(args, 1)?.as_int()? as u64;
                    Ok(Value::Unit)
                }
                "u64" => {
                    let mut bytes = [0u8; 8];
                    random_bytes(world, c, &mut bytes)?;
                    Ok(Value::Int {
                        kind: laser_sema::types::IntKind::U64,
                        value: u64::from_le_bytes(bytes) as i128,
                    })
                }
                "bytes" => {
                    let mut bytes = vec![0; arg(args, 1)?.as_index()?];
                    random_bytes(world, c, &mut bytes)?;
                    Ok(Value::Bytes(bytes.into()))
                }
                "get" => {
                    let key = arg(args, 1)?.as_str()?;
                    let value = if host {
                        std::env::var(key).ok()
                    } else {
                        world.caps[c.set].env.get(key).cloned()
                    };
                    Ok(value
                        .map(Value::string)
                        .map(Value::some)
                        .unwrap_or_else(Value::none))
                }
                "set" => {
                    fake_only(host)?;
                    world.caps[c.set].env.insert(
                        arg(args, 1)?.as_str()?.into(),
                        arg(args, 2)?.as_str()?.into(),
                    );
                    Ok(Value::Unit)
                }
                _ => Err(Trap::unsupported(name)),
            }
        }
        "net" => {
            let c = cap(arg(args, 0)?, CapKind::Net)?;
            world.effect(task, c, method, &args[1..]);
            match method {
                "https_origin" => {
                    let origin = arg(args, 1)?.as_str()?;
                    Ok(if valid_origin(origin) {
                        Value::ok(Value::HttpClient {
                            cap: c,
                            origin: origin.into(),
                        })
                    } else {
                        Value::err(Value::Enum {
                            def: NET_ERROR,
                            variant: 4,
                            payload: vec![],
                        })
                    })
                }
                "lose_acknowledgement" => {
                    fake_only(world.caps[c.set].host_epoch.is_some())?;
                    if let Some(index) = world.caps[c.set]
                        .pending
                        .iter()
                        .position(|op| world.operations[op].write)
                    {
                        let op = world.caps[c.set].pending.remove(index).unwrap();
                        world.complete(op, Value::Unit);
                    } else {
                        world.caps[c.set].responses.push_back(Value::Unit);
                    }
                    Ok(Value::Unit)
                }
                "resolve_as" => {
                    fake_only(world.caps[c.set].host_epoch.is_some())?;
                    world.caps[c.set]
                        .resolutions
                        .push_back(arg(args, 1)?.clone());
                    world.resolve_ready(c.set);
                    Ok(Value::Unit)
                }
                _ => Err(Trap::unsupported(name)),
            }
        }
        "http" => {
            let Value::HttpClient { cap, origin } = arg(args, 0)? else {
                return Err(Trap::type_error("HttpClient"));
            };
            if method == "origin" {
                return Ok(Value::string(origin.as_str()));
            }
            let path = arg(args, 1)?.as_str()?;
            if !path.starts_with('/')
                || path.starts_with("//")
                || path.contains('\\')
                || path.chars().any(char::is_control)
            {
                return Err(Trap::type_error("origin-relative HTTP path"));
            }
            let request = Value::Record {
                def: world.type_def("Request", REQUEST),
                fields: vec![
                    ("method".into(), Value::string(method.to_uppercase())),
                    ("origin".into(), Value::string(origin.as_str())),
                    ("path".into(), Value::string(path)),
                    (
                        "body".into(),
                        if matches!(method, "post" | "put") {
                            arg(args, 2)?.clone()
                        } else {
                            Value::Bytes(vec![].into())
                        },
                    ),
                ],
            };
            Ok(super::future(
                world,
                crate::heap::FutureKind::Fetch { cap: *cap, request },
            ))
        }
        "unresolved" => {
            let r = resource(arg(args, 0)?)?;
            if method == "close" {
                world.check_resource_close(task, r)?;
                return Ok(Value::Unit);
            }
            let obligation = world
                .obligations
                .get(&r)
                .ok_or_else(|| Trap::new("E_USE_AFTER_MOVE", "obligation already discharged"))?;
            if obligation.resolver.is_some() {
                return Err(Trap::new(
                    "E_USE_AFTER_MOVE",
                    "obligation already transferred",
                ));
            }
            match method {
                "recovery_id" => {
                    let id = obligation.recovery.clone();
                    Ok(world.heap.frozen(Value::Record {
                        def: world.type_def("RecoveryId", RECOVERY_ID),
                        fields: vec![("id".into(), Value::string(id))],
                    }))
                }
                "resolve" => {
                    arg(args, 1)?;
                    Ok(world.runtime_future(r, "resolve"))
                }
                "transfer" => {
                    let to = resource(arg(args, 1)?)?;
                    world.trace.emit(
                        task,
                        "effect",
                        [
                            ("capability", "Unresolved".into()),
                            ("operation", "transfer".into()),
                            ("resolver", (to.index as i64).into()),
                        ],
                    );
                    if !world.is_open(to) {
                        // A refused transfer hands the obligation back: `Err(self)`.
                        // @ref LLP 0007#second-iteration--folding-in-the-2026-10-21-amendments — P25
                        return Ok(Value::err(arg(args, 0)?.clone()));
                    }
                    let pending = world
                        .resolvers
                        .get_mut(&to)
                        .ok_or_else(|| Trap::type_error("Resolver"))?;
                    if obligation.resolver.is_some() {
                        return Err(Trap::new(
                            "E_USE_AFTER_MOVE",
                            "obligation already transferred",
                        ));
                    }
                    pending.push_back(r);
                    world.heap.resource_mut(to)?.retained.push(r);
                    world.obligations.get_mut(&r).unwrap().resolver = Some(to);
                    Ok(Value::ok(Value::Unit))
                }
                "accept" => {
                    let policy = world.snapshot(arg(args, 1)?, 0);
                    world.trace.emit(
                        task,
                        "effect",
                        [
                            ("capability", "Unresolved".into()),
                            ("operation", "accept".into()),
                            ("policy", policy),
                        ],
                    );
                    world.discharge(task, r)?;
                    Ok(Value::Unit)
                }
                _ => Err(Trap::unsupported(name)),
            }
        }
        "resolver" => {
            if method == "new" {
                let r =
                    world.open_resource(task, world.type_def("Resolver", RESOLVER), vec![], false);
                world.resolvers.insert(r, Default::default());
                return Ok(Value::Resource(r));
            }
            let r = resource(arg(args, 0)?)?;
            match method {
                "handle" => Ok(Value::Handle(r)),
                "pending" => Ok(Value::size(
                    world
                        .resolvers
                        .get(&r)
                        .ok_or_else(|| Trap::type_error("Resolver"))?
                        .len(),
                )),
                "drain" => Ok(world.runtime_future(r, "resolver_drain")),
                "close" => {
                    world.check_resource_close(task, r)?;
                    world.mark_closed(task, r)?;
                    Ok(Value::Unit)
                }
                _ => Err(Trap::unsupported(name)),
            }
        }
        "timer" => {
            let r = resource(arg(args, 0)?)?;
            if method == "close" {
                world.check_resource_close(task, r)?;
                world.mark_closed(task, r)?;
                Ok(Value::Unit)
            } else {
                Ok(world.runtime_future(r, "timer"))
            }
        }
        "clock" => {
            let c = cap(arg(args, 0)?, CapKind::Clock)?;
            let ms = arg(args, 1)?.as_int()?;
            let due = due(world, c, ms)?;
            world.effect(task, c, "timer", &args[1..]);
            let r = world.open_resource(task, world.type_def("Timer", TIMER), vec![], false);
            world.timers.insert(r, (c, due));
            Ok(Value::Resource(r))
        }
        "scope" => {
            let r = resource(arg(args, 0)?)?;
            match method {
                "deadline" => {
                    let c = cap(arg(args, 1)?, CapKind::Clock)?;
                    let due = due(world, c, arg(args, 2)?.as_int()?)?;
                    world.effect(task, c, "deadline", &args[2..]);
                    world.deadlines.push((r, c, due));
                    world.advance(c.set, 0)?;
                    Ok(Value::Unit)
                }
                "run_until_cancelled" => Ok(world.runtime_future(r, "scope_cancel")),
                "drain" => Ok(world.runtime_future(r, "scope_drain")),
                _ => Err(Trap::unsupported(name)),
            }
        }
        _ => Err(Trap::unsupported(name)),
    }
}
fn fake_only(host: bool) -> RuntimeResult<()> {
    if host {
        Err(Trap::new(
            "E_FORGED_CAPABILITY",
            "fake operation on a host capability",
        ))
    } else {
        Ok(())
    }
}
fn due(world: &World, cap: CapRef, ms: i128) -> RuntimeResult<i128> {
    if ms < 0 {
        return Err(Trap::new("E_OVERFLOW", "negative timer duration"));
    }
    let n = world
        .clock_now(cap.set)
        .checked_add(ms)
        .ok_or_else(|| Trap::new("E_OVERFLOW", "timer overflow"))?;
    crate::numbers::checked(laser_sema::types::IntKind::I53, n)?;
    Ok(n)
}
fn random_bytes(world: &mut World, cap: CapRef, bytes: &mut [u8]) -> RuntimeResult<()> {
    if world.caps[cap.set].host_epoch.is_some() {
        return std::fs::File::open("/dev/urandom")
            .and_then(|mut f| f.read_exact(bytes))
            .map_err(|e| Trap::new("E_UNREACHABLE", format!("OS randomness unavailable: {e}")));
    }
    for chunk in bytes.chunks_mut(8) {
        let state = &mut world.caps[cap.set].random;
        *state = state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^= z >> 31;
        chunk.copy_from_slice(&z.to_le_bytes()[..chunk.len()]);
    }
    Ok(())
}
fn valid_origin(origin: &str) -> bool {
    let Some(authority) = origin.strip_prefix("https://") else {
        return false;
    };
    if authority.is_empty()
        || authority
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || "/\\?#@".contains(c))
    {
        return false;
    }
    let (host, port) = if let Some(end) = authority
        .strip_prefix('[')
        .and_then(|s| s.find(']').map(|i| i + 1))
    {
        if authority[1..end].parse::<std::net::Ipv6Addr>().is_err() {
            return false;
        }
        (&authority[..=end], &authority[end + 1..])
    } else {
        let (host, port) = authority
            .split_once(':')
            .map(|(h, p)| (h, Some(p)))
            .unwrap_or((authority, None));
        if host.is_empty()
            || !host
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
            || host
                .split('.')
                .any(|s| s.is_empty() || s.starts_with('-') || s.ends_with('-'))
        {
            return false;
        }
        (host, port.map(|_| &authority[host.len()..]).unwrap_or(""))
    };
    !host.is_empty()
        && (port.is_empty()
            || port.strip_prefix(':').is_some_and(|p| {
                !p.is_empty()
                    && p.bytes().all(|b| b.is_ascii_digit())
                    && p.parse::<u16>().is_ok_and(|n| n > 0)
            }))
}

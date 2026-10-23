use super::arg;
use crate::{
    fault::{RuntimeResult, Trap},
    heap::Heap,
    value::Value,
};
use std::cmp::Ordering;

pub(super) fn invoke(heap: &Heap, name: &str, args: &mut [Value]) -> RuntimeResult<Value> {
    if name.ends_with(".from_entries") || name.ends_with(".from_list") {
        return from_sequence(heap, name, args);
    }
    if name == "hashmap.empty" {
        return Ok(Value::HashMap(vec![]));
    }
    if name == "hashset.empty" {
        return Ok(Value::HashSet(vec![]));
    }
    if matches!(name, "list.empty" | "map.empty" | "set.empty") {
        return Ok(match name {
            "list.empty" => Value::List((vec![]).into()),
            "map.empty" => Value::Map(vec![]),
            _ => Value::Set(vec![]),
        });
    }
    let tail = args.get(1..).unwrap_or(&[]).to_vec();
    let receiver = args
        .first_mut()
        .ok_or_else(|| Trap::type_error("collection receiver"))?;
    match receiver {
        Value::List(xs) => list(heap, name, xs, &tail),
        Value::HashMap(xs) => hash_map(heap, name, xs, &tail),
        Value::HashSet(xs) => hash_set(heap, name, xs, &tail),
        Value::Map(xs) => map(heap, name, xs, &tail),
        Value::Set(xs) => set(heap, name, xs, &tail),
        _ => Err(Trap::type_error("collection")),
    }
}
fn bounds() -> Trap {
    Trap::new("E_INDEX_OUT_OF_RANGE", "collection index outside bounds")
}
fn list(heap: &Heap, name: &str, xs: &mut Vec<Value>, args: &[Value]) -> RuntimeResult<Value> {
    Ok(match name {
        "list.zip" => {
            let Value::List(other) = arg(args, 0)? else {
                return Err(Trap::type_error("List"));
            };
            Value::List(
                xs.iter()
                    .zip(other)
                    .map(|(a, b)| Value::Tuple(vec![a.clone(), b.clone()]))
                    .collect(),
            )
        }
        "list.enumerate" => Value::List(
            xs.iter()
                .enumerate()
                .map(|(i, x)| Value::Tuple(vec![Value::size(i), x.clone()]))
                .collect(),
        ),
        "list.take" => Value::List(xs.iter().take(arg(args, 0)?.as_index()?).cloned().collect()),
        "list.skip" => Value::List(xs.iter().skip(arg(args, 0)?.as_index()?).cloned().collect()),
        "list.len" => Value::size(xs.len()),
        "list.is_empty" => Value::Bool(xs.is_empty()),
        "list.push" => {
            xs.push(arg(args, 0)?.clone());
            Value::Unit
        }
        "list.pop" => xs.pop().map(Value::some).unwrap_or_else(Value::none),
        "list.insert" => {
            let i = arg(args, 0)?.as_index()?;
            if i > xs.len() {
                return Err(bounds());
            }
            xs.insert(i, arg(args, 1)?.clone());
            Value::Unit
        }
        "list.remove" => {
            let i = arg(args, 0)?.as_index()?;
            if i >= xs.len() {
                return Err(bounds());
            }
            xs.remove(i)
        }
        "list.clear" => {
            xs.clear();
            Value::Unit
        }
        "list.extend" => {
            let Value::List(other) = arg(args, 0)? else {
                return Err(Trap::type_error("List"));
            };
            xs.extend_from_slice(other);
            Value::Unit
        }
        "list.get" => xs
            .get(arg(args, 0)?.as_index()?)
            .cloned()
            .map(Value::some)
            .unwrap_or_else(Value::none),
        "list.first" => xs
            .first()
            .cloned()
            .map(Value::some)
            .unwrap_or_else(Value::none),
        "list.last" => xs
            .last()
            .cloned()
            .map(Value::some)
            .unwrap_or_else(Value::none),
        "list.contains" => Value::Bool(xs.iter().any(|x| heap.equal(x, &args[0]))),
        "list.index_of" => xs
            .iter()
            .position(|x| heap.equal(x, &args[0]))
            .map(|i| Value::some(Value::size(i)))
            .unwrap_or_else(Value::none),
        "list.slice" => {
            let (start, end) = (arg(args, 0)?.as_index()?, arg(args, 1)?.as_index()?);
            Value::List((xs.get(start..end).ok_or_else(bounds)?.to_vec()).into())
        }
        "list.reverse" => {
            xs.reverse();
            Value::Unit
        }
        "list.sort" => {
            for x in xs.iter() {
                heap.compare(x, x)?;
            }
            let mut failure = None;
            xs.sort_by(|a, b| match heap.compare(a, b) {
                Ok(c) => c,
                Err(e) => {
                    failure = Some(e);
                    Ordering::Equal
                }
            });
            if let Some(error) = failure {
                return Err(error);
            }
            Value::Unit
        }
        "list.join" => {
            let sep = arg(args, 0)?.as_str()?;
            Value::string(xs.iter().map(Value::display).collect::<Vec<_>>().join(sep))
        }
        _ => return Err(Trap::unsupported(format!("collection intrinsic {name}"))),
    })
}
fn map(
    heap: &Heap,
    name: &str,
    xs: &mut Vec<(Value, Value)>,
    args: &[Value],
) -> RuntimeResult<Value> {
    Ok(match name {
        "map.entries" => Value::List(
            xs.iter()
                .map(|(k, v)| Value::Tuple(vec![k.clone(), v.clone()]))
                .collect(),
        ),
        "map.len" => Value::size(xs.len()),
        "map.is_empty" => Value::Bool(xs.is_empty()),
        "map.insert" => {
            let key = arg(args, 0)?;
            let value = arg(args, 1)?.clone();
            match heap.search(xs, key)? {
                Ok(i) => Value::some(std::mem::replace(&mut xs[i].1, value)),
                Err(i) => {
                    xs.insert(i, (key.clone(), value));
                    Value::none()
                }
            }
        }
        "map.remove" => match heap.search(xs, arg(args, 0)?)? {
            Ok(i) => Value::some(xs.remove(i).1),
            Err(_) => Value::none(),
        },
        "map.contains" => Value::Bool(heap.search(xs, arg(args, 0)?)?.is_ok()),
        "map.get" => match heap.search(xs, arg(args, 0)?)? {
            Ok(i) => Value::some(xs[i].1.clone()),
            Err(_) => Value::none(),
        },
        "map.keys" => Value::List(xs.iter().map(|(k, _)| k.clone()).collect()),
        "map.values" => Value::List(xs.iter().map(|(_, v)| v.clone()).collect()),
        "map.clear" => {
            xs.clear();
            Value::Unit
        }
        _ => return Err(Trap::unsupported(name)),
    })
}
fn set(heap: &Heap, name: &str, xs: &mut Vec<Value>, args: &[Value]) -> RuntimeResult<Value> {
    if name == "set.len" {
        return Ok(Value::size(xs.len()));
    }
    if name == "set.to_list" {
        return Ok(Value::List((xs.clone()).into()));
    }
    let key = arg(args, 0)?;
    heap.compare(key, key)?;
    let (mut lo, mut hi) = (0, xs.len());
    let mut found = false;
    while lo < hi {
        let m = (lo + hi) / 2;
        match heap.compare(&xs[m], key)? {
            Ordering::Less => lo = m + 1,
            Ordering::Greater => hi = m,
            Ordering::Equal => {
                lo = m;
                found = true;
                break;
            }
        }
    }
    Ok(match name {
        "set.insert" => {
            if !found {
                xs.insert(lo, key.clone());
            }
            Value::Bool(!found)
        }
        "set.remove" => {
            if found {
                xs.remove(lo);
            }
            Value::Bool(found)
        }
        "set.contains" => Value::Bool(found),
        _ => return Err(Trap::unsupported(name)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_and_sets_are_sorted_and_reject_floats() {
        let heap = Heap::default();
        let mut map = Value::Map(vec![]);
        for key in [3, 1, 2, 1] {
            let mut args = vec![map, Value::int(key), Value::int(key * 10)];
            invoke(&heap, "map.insert", &mut args).unwrap();
            map = args.remove(0);
        }
        assert_eq!(
            invoke(&heap, "map.keys", &mut [map]).unwrap(),
            Value::List((vec![Value::int(1), Value::int(2), Value::int(3)]).into())
        );
        assert!(
            invoke(
                &heap,
                "map.insert",
                &mut [Value::Map(vec![]), Value::Float(1.0), Value::Unit]
            )
            .is_err()
        );
    }
}

fn hash_map(
    heap: &Heap,
    name: &str,
    xs: &mut Vec<(Value, Value)>,
    args: &[Value],
) -> RuntimeResult<Value> {
    let method = name.strip_prefix("hashmap.").unwrap_or(name);
    if matches!(
        method,
        "entries" | "keys" | "values" | "len" | "is_empty" | "clear"
    ) {
        return map(heap, &format!("map.{method}"), xs, args);
    }
    let key = arg(args, 0)?;
    let hash = heap.structural_hash(key);
    let index = xs
        .iter()
        .position(|(k, _)| heap.structural_hash(k) == hash && heap.equal(k, key));
    Ok(match method {
        "contains" => Value::Bool(index.is_some()),
        "get" => index
            .map(|i| Value::some(xs[i].1.clone()))
            .unwrap_or_else(Value::none),
        "remove" => index
            .map(|i| Value::some(xs.remove(i).1))
            .unwrap_or_else(Value::none),
        "insert" => {
            let value = arg(args, 1)?.clone();
            if let Some(i) = index {
                Value::some(std::mem::replace(&mut xs[i].1, value))
            } else {
                xs.push((key.clone(), value));
                Value::none()
            }
        }
        _ => return Err(Trap::unsupported(name)),
    })
}
fn hash_set(heap: &Heap, name: &str, xs: &mut Vec<Value>, args: &[Value]) -> RuntimeResult<Value> {
    match name {
        "hashset.len" => return Ok(Value::size(xs.len())),
        "hashset.to_list" => return Ok(Value::List((xs.clone()).into())),
        _ => {}
    }
    let key = arg(args, 0)?;
    let hash = heap.structural_hash(key);
    let index = xs
        .iter()
        .position(|k| heap.structural_hash(k) == hash && heap.equal(k, key));
    Ok(match name {
        "hashset.contains" => Value::Bool(index.is_some()),
        "hashset.remove" => {
            if let Some(i) = index {
                xs.remove(i);
            }
            Value::Bool(index.is_some())
        }
        "hashset.insert" => {
            if index.is_none() {
                xs.push(key.clone());
            }
            Value::Bool(index.is_none())
        }
        _ => return Err(Trap::unsupported(name)),
    })
}
// @ref LLP 0001.002#42-composite-types — every bulk constructor must explicitly choose duplicate handling
fn from_sequence(heap: &Heap, name: &str, args: &[Value]) -> RuntimeResult<Value> {
    let Value::List(items) = arg(args, 0)? else {
        return Err(Trap::type_error("List"));
    };
    let Value::Enum {
        variant: policy, ..
    } = arg(args, 1)?
    else {
        return Err(Trap::type_error("CollisionPolicy"));
    };
    if *policy > 2 {
        return Err(Trap::type_error("CollisionPolicy"));
    }
    let prefix = name.split('.').next().unwrap();
    let mut collection = invoke(heap, &format!("{prefix}.empty"), &mut [])?;
    for item in items {
        let (key, value) = if name.ends_with("from_entries") {
            let Value::Tuple(pair) = item else {
                return Err(Trap::type_error("entry tuple"));
            };
            (arg(pair, 0)?.clone(), Some(arg(pair, 1)?.clone()))
        } else {
            (item.clone(), None)
        };
        let duplicate = invoke(
            heap,
            &format!("{prefix}.contains"),
            &mut [collection.clone(), key.clone()],
        )?
        .as_bool()?;
        if duplicate {
            if *policy == 0 {
                return Ok(Value::err(Value::Enum {
                    def: crate::value::COLLISION_ERROR,
                    variant: 0,
                    payload: vec![key],
                }));
            }
            if *policy == 1 {
                continue;
            }
        }
        let mut insert = vec![collection, key];
        if let Some(value) = value {
            insert.push(value);
        }
        invoke(heap, &format!("{prefix}.insert"), &mut insert)?;
        collection = insert.remove(0);
    }
    Ok(Value::ok(collection))
}

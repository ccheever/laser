//! What a library gives, as values of JavaScript. A number goes through `Value::from_f64`, which knows only one NaN.
use crate::about::Field;
use crate::quick::typed;
use crate::{Arg, Kind};
use ibex_heap::{ElementsKind, OutOfMemory};
use ibex_value::Value;
use ibex_vm::Vm;
use ibex_vm::array::{alloc_array, array_push};
use ibex_vm::bigint::{BigIntVal, alloc_bigint};
use ibex_vm::object::{alloc_object_with_proto, put_own_prop_unchecked};
use ibex_vm::root::RootScope;
use ibex_vm::typed_array::{alloc_array_buffer_from_box, alloc_typed_array_view};

/// Why something could not become a value.
pub enum Bad {
    Memory,
    Text,
}
impl From<OutOfMemory> for Bad {
    fn from(_: OutOfMemory) -> Bad {
        Bad::Memory
    }
}
type Got = Result<Value, Bad>;

/// The library writes a word as 8 bytes, a float as an f64, and all else as it lies.
pub fn give(vm: &mut Vm, k: Option<Kind>, out: *const u8) -> Got {
    let word = unsafe { (out as *const u64).read() };
    match k {
        None => Ok(Value::UNDEFINED),
        Some(k) if simple(k) => one(vm, k, word),
        Some(k) => lying(vm, k, out),
    }
}

/// An argument of a function that JavaScript brought along.
pub fn argument(vm: &mut Vm, k: Kind, a: Arg) -> Got {
    match k {
        Kind::List(inner) => list(vm, *inner, a.v as *const u8, a.n as usize),
        Kind::Text => text(vm, a.v as *const u8, a.n as usize),
        k if simple(k) => one(vm, k, a.v),
        k => lying(vm, k, a.v as *const u8),
    }
}

/// Does this fit into a word?
pub fn simple(k: Kind) -> bool {
    !matches!(k, Kind::Text | Kind::Record(_) | Kind::List(_) | Kind::Array(..)) && !matches!(k, Kind::Sum(s) if !s.flat)
}

fn one(vm: &mut Vm, k: Kind, word: u64) -> Got {
    Ok(match k {
        Kind::Bool => Value::from_bool(word != 0),
        Kind::F32 | Kind::F64 => Value::from_f64(f64::from_bits(word)),
        Kind::U64 => alloc_bigint(vm, &BigIntVal::from_u64(word))?,
        Kind::I64 => alloc_bigint(vm, &BigIntVal::from_i64(word as i64))?,
        Kind::Sum(s) => name(vm, s.cases.get(word as usize).map_or("", |c| c.0))?,
        _ => Value::from_f64(word as i64 as f64),
    })
}

/// The names of cases are few, and Ibex keeps one string for each.
fn name(vm: &mut Vm, name: &str) -> Got {
    let atom = vm.try_intern_atom(name)?;
    Ok(Value::from_string(vm.get_atom_str_cell(atom)?))
}

fn text(vm: &mut Vm, at: *const u8, n: usize) -> Got {
    let bytes = if n == 0 { &[][..] } else { unsafe { std::slice::from_raw_parts(at, n) } };
    let text = std::str::from_utf8(bytes).map_err(|_| Bad::Text)?;
    Ok(Value::from_string(vm.alloc_str(text)?))
}

fn list(vm: &mut Vm, k: Kind, at: *const u8, n: usize) -> Got {
    let size = k.size();
    if let Some(kind) = typed(k) {
        let bytes: Box<[u8]> = if n == 0 { Box::new([]) } else { unsafe { std::slice::from_raw_parts(at, n * size) }.into() };
        let buffer = alloc_array_buffer_from_box(vm, bytes)?;
        return Ok(Value::from_object(alloc_typed_array_view(vm, kind, buffer, 0, n)?));
    }
    let mut scope = vm.root_scope();
    let all = alloc_array(scope.vm(), n, ElementsKind::PackedValues)?;
    let all = scope.root(Value::from_object(all));
    for i in 0..n {
        let v = lying(scope.vm(), k, unsafe { at.add(i * size) })?;
        let to = scope.get_ptr(all);
        array_push(scope.vm(), to, v)?;
    }
    Ok(scope.get(all))
}

/// A value from memory. Making an object may move all others, so each one is held by a root.
fn lying(vm: &mut Vm, k: Kind, at: *const u8) -> Got {
    macro_rules! read {
        ($t:ty) => { unsafe { (at as *const $t).read_unaligned() } };
    }
    let at_list = |i: usize| unsafe { (at as *const u64).add(i).read_unaligned() };
    let word = match k {
        Kind::U8 | Kind::Bool => read!(u8) as u64,
        Kind::U16 => read!(u16) as u64,
        Kind::U32 => read!(u32) as u64,
        Kind::I8 => read!(i8) as u64,
        Kind::I16 => read!(i16) as u64,
        Kind::I32 => read!(i32) as u64,
        Kind::F32 => (read!(f32) as f64).to_bits(),
        Kind::U64 | Kind::I64 | Kind::F64 => read!(u64),
        Kind::Sum(s) if s.flat => read!(u32) as u64,
        Kind::Text => return text(vm, at_list(0) as *const u8, at_list(1) as u32 as usize),
        Kind::List(inner) => return list(vm, *inner, at_list(0) as *const u8, at_list(1) as u32 as usize),
        Kind::Array(inner, n) => return list(vm, *inner, at, n),
        Kind::Record(r) => return object(vm, None, &r.fields, at),
        Kind::Sum(s) => {
            let (name, parts) = &s.cases[read!(u32) as usize];
            return object(vm, Some(name), parts, at);
        }
        Kind::Held(_) => return Ok(Value::UNDEFINED),
    };
    one(vm, k, word)
}

fn object(vm: &mut Vm, is: Option<&str>, fields: &[Field], at: *const u8) -> Got {
    let mut scope = vm.root_scope();
    let proto = scope.vm().roots.intrinsics.object_proto;
    let made = alloc_object_with_proto(scope.vm(), proto, (fields.len() + is.is_some() as usize) as u16)?;
    let made = scope.root(Value::from_object(made));
    let put = |scope: &mut RootScope, key: &str, v: Value| -> Result<(), Bad> {
        let v = scope.root(v);
        let atom = scope.vm().try_intern_atom(key)?;
        let (to, v) = (scope.get_ptr(made), scope.get(v));
        Ok(put_own_prop_unchecked(scope.vm(), to, atom, v)?)
    };
    if let Some(is) = is {
        let v = name(scope.vm(), is)?;
        put(&mut scope, "is", v)?;
    }
    for f in fields {
        let v = lying(scope.vm(), f.kind, unsafe { at.add(f.at) })?;
        put(&mut scope, f.name, v)?;
    }
    Ok(scope.get(made))
}

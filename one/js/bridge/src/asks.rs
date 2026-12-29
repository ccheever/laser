//! A library calls a function of JavaScript that it was given for this call.
//!
//! The collector may move everything meanwhile, and JavaScript may change whatever it likes. So a function that can come here was given copies of
//! all lists, and nothing of JavaScript's is lent. If the function throws, the library goes back to its door, and the error goes on from there.
use crate::read::{No, Reader, Room};
use crate::{Arg, Function, back};
use ibex_value::Value;
use ibex_vm::Vm;
use std::cell::Cell;

pub type Ask = unsafe extern "C" fn(u32, *const Arg, *mut u64) -> u32;

/// The call that is running, for as long as it may ask.
pub struct Frame {
    vm: *mut Vm,
    f: &'static Function,
    roots: usize,                                           // the object from JavaScript, its functions in the order of `f.asks`, and what was thrown
    was: *const Frame,
}
thread_local!(static NOW: Cell<*const Frame> = const { Cell::new(std::ptr::null()) });

/// Take the functions out of the object, once, before anything runs.
pub fn look(vm: &mut Vm, f: &'static Function, js: Value) -> Result<usize, No> {
    let lib = f.lib.get().unwrap();
    let names: Vec<_> = f.asks.iter().map(|i| lib.asks[*i].name).collect();
    let mut found = vec![];
    if js.is_object() {
        for n in &names {
            found.extend(ibex_seam::get_plain_prop(vm, js, n).ok().filter(|v| matches!(crate::read::kind_of(vm, *v), Some((ibex_heap::CellKind::Closure | ibex_heap::CellKind::NativeFn, _)))));
        }
    }
    if found.len() < names.len() {
        return crate::read::no(vm, js, format!("an object with {}", names.join(" and ")));
    }
    let at = vm.push_root(js);
    for v in found {
        vm.push_root(v);
    }
    vm.push_root(Value::UNDEFINED);
    Ok(at)
}

pub fn during(vm: &mut Vm, f: &'static Function, roots: usize, job: impl FnOnce() -> u32) -> u32 {
    let frame = Frame { vm, f, roots, was: NOW.get() };
    NOW.set(&frame);
    let code = job();
    NOW.set(frame.was);
    code
}
pub fn thrown(vm: &Vm, f: &'static Function, roots: usize) -> Value {
    vm.root_at(roots + 1 + f.asks.len())
}

/// The library calls this.
pub unsafe extern "C" fn ask(which: u32, args: *const Arg, out: *mut u64) -> u32 {
    let frame = unsafe { &*NOW.get() };
    let vm = unsafe { &mut *frame.vm };
    let a = &frame.f.lib.get().unwrap().asks[which as usize];
    let i = frame.f.asks.iter().position(|x| *x == which as usize).unwrap();
    let top = vm.push_root(Value::UNDEFINED);
    let mut call = || -> Result<u64, Value> {
        let fail = |vm: &mut Vm, why: String| vm.make_type_error(&format!("{}: {why}", a.name));
        for (n, k) in a.takes.iter().enumerate() {
            let v = back::argument(vm, *k, unsafe { *args.add(n) }).map_err(|e| match e {
                back::Bad::Memory => Value::UNDEFINED,
                back::Bad::Text => fail(vm, format!("what it gets: {}", crate::NO_TEXT)),
            })?;
            vm.push_root(v);
        }
        let all: Vec<Value> = (0..a.takes.len()).map(|n| vm.root_at(top + 1 + n)).collect();
        let (js, f) = (vm.root_at(frame.roots), vm.root_at(frame.roots + 1 + i));
        let gave = vm.call_value(f, js, &all)?;
        let Some(k) = a.gives else { return Ok(0) };
        let mut room = Room::default();
        let got = Reader::new(vm, &mut room).take(gave, k, false).map(|a| a.v);
        got.map_err(|e| fail(vm, format!("what it gave: {}", e.what)))
    };
    let got = call();
    if let Err(e) = got {
        vm.set_root(frame.roots + 1 + frame.f.asks.len(), e);
    }
    vm.pop_roots(top);
    match got {
        Ok(x) => {
            unsafe { *out = x };
            0
        }
        Err(_) => 1,
    }
}

//! What JavaScript holds of a library: a tree, a map, whatever a `pub fn` may change. LLP 0068.012 says when it ends.
//!
//! JavaScript has an ArrayBuffer that can only be read, with a number in it, and a class in the `.mjs` keeps it where nobody can get at it. The
//! number says which entry it is here, and the entry knows where the bytes of that buffer lie. So nobody can make one up: a buffer with the
//! same number lies somewhere else. The bytes are counted, and when only the entry is left to count, the collector has let go of the
//! buffer, and what it stood for ends. That is the net. The way is `end()`.
use crate::about::Class;
use crate::read::{No, named};
use ibex_heap::{ArrayBufferCell, CellKind};
use ibex_value::Value;
use ibex_vm::Vm;
use std::sync::{Arc, Mutex, MutexGuard};

struct Entry {
    token: Arc<[u8]>,
    it: u64,                                                // where the library has it, or 0 if it has ended
    class: &'static Class,
    vm: usize,                                              // whose it is, because two threads may each have an Ibex
    busy: i32,                                              // how many calls look at it right now, or -1 if one may change it
}

#[derive(Default)]
struct All {
    entries: Vec<Option<Entry>>,
    free: Vec<usize>,
    sweep_at: usize,
}

static ALL: Mutex<All> = Mutex::new(All { entries: Vec::new(), free: Vec::new(), sweep_at: 256 });
fn all() -> MutexGuard<'static, All> {
    ALL.lock().unwrap_or_else(|e| e.into_inner())
}

impl All {
    fn sweep(&mut self) {
        for i in 0..self.entries.len() {
            if self.entries[i].as_ref().is_some_and(|e| Arc::strong_count(&e.token) == 1) {
                let e = self.entries[i].take().unwrap();
                if e.it != 0 {
                    unsafe { (e.class.end)(e.it) };
                }
                self.free.push(i);
            }
        }
        self.sweep_at = 256.max(2 * (self.entries.len() - self.free.len()));
    }
    fn find(&mut self, vm: &Vm, v: Value) -> Option<&mut Entry> {
        let (_, p) = crate::read::kind_of(vm, v).filter(|(k, _)| *k == CellKind::ArrayBuffer)?;
        let ab = unsafe { &*(vm.heap.ptr_to_raw(p) as *const ArrayBufferCell) };
        let (base, 8) = vm.heap.ept.resolve_buffer_ro(ab.ept_handle)? else { return None };
        let i = unsafe { (base as *const u64).read_unaligned() } as usize;
        self.entries.get_mut(i)?.as_mut().filter(|e| e.token.as_ptr() == base && e.vm == vm.heap.cage_base() as usize)
    }
}

/// End everything that JavaScript has let go of. This happens by itself when there are many. A host may ask for it after a collection.
pub fn sweep() {
    all().sweep();
}

/// How many there are that have not ended.
pub fn count() -> usize {
    all().entries.iter().flatten().filter(|e| e.it != 0).count()
}

/// JavaScript gets something new to hold. If there is no memory for that, it ends right away.
pub fn hold(vm: &mut Vm, class: &'static Class, it: u64) -> Option<Value> {
    if it == 0 {
        return None;
    }
    let token = {
        let mut all = all();
        if all.entries.len() - all.free.len() >= all.sweep_at {
            all.sweep();
        }
        let i = all.free.pop().unwrap_or(all.entries.len());
        let token: Arc<[u8]> = Arc::from((i as u64).to_ne_bytes());
        let e = Some(Entry { token: token.clone(), it, class, vm: vm.heap.cage_base() as usize, busy: 0 });
        if i < all.entries.len() { all.entries[i] = e } else { all.entries.push(e) }
        token
    };
    ibex_vm::typed_array::alloc_shared_array_buffer(vm, token).ok().map(Value::from_object)      // without a buffer nobody counts it, and the next sweep ends it
}

/// Where the library has it.
pub fn find(vm: &Vm, v: Value, class: &'static Class, edit: bool) -> Result<u64, No> {
    match all().find(vm, v).filter(|e| std::ptr::eq(e.class, class)) {
        None => Err(No::new(format!("expected a {}, found {}", class.name, named(vm, v)))),
        Some(e) if e.it == 0 => Err(No::new(format!("this {} has ended", class.name))),
        Some(e) if e.busy < 0 || edit && e.busy > 0 => Err(No::new(format!("this {} is in use: a function that was given it is still running", class.name))),
        Some(e) => Ok(e.it),
    }
}

/// A call begins or is over in which JavaScript may call again.
pub fn busy(vm: &Vm, v: Value, edit: bool, on: bool) {
    if let Some(e) = all().find(vm, v) {
        e.busy = if edit { -(on as i32) } else { e.busy + if on { 1 } else { -1 } };
    }
}

/// It ends now. False if somebody is still using it.
pub fn end(vm: &Vm, v: Value) -> Result<(), String> {
    let (it, class) = match all().find(vm, v) {
        None => return Err("end: this is nothing that a library has made".into()),
        Some(e) if e.busy != 0 => return Err(format!("end: this {} is in use: a function that was given it is still running", e.class.name)),
        Some(e) => (std::mem::take(&mut e.it), e.class),
    };
    if it != 0 {
        unsafe { (class.end)(it) };
    }
    Ok(())
}

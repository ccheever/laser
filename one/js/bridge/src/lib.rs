//! Functions of a Laser library, callable from JavaScript that runs in Ibex. LLP 0068.001 and 0068.012 have the rules, and `r/js.py` writes
//! the library.
//!
//! A call has three parts. `quick` looks at the arguments without running any JavaScript, and lends or copies what it knows well. What it
//! does not know well goes through `read`, which says what is right. `back` makes a value of what comes out. A stop is an error that JavaScript
//! can catch, and the same one whichever way the arguments came. `held` has what JavaScript keeps, and `asks` calls the other way.
mod about;
mod asks;
mod back;
pub mod held;
pub mod quick;
pub mod read;

pub use about::{Ask, Class, Field, Function, Kind, Library, Param, Record, Sum, Words, load};
use ibex_value::Value;
use ibex_vm::Vm;
use ibex_vm::host::{alloc_external_native_method, register_external_native};
use ibex_vm::object::{alloc_object_with_proto, put_own_prop_unchecked};
use quick::{Laid, Look};
use read::{No, Reader, Room};
use std::cell::Cell;
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

const NO_TEXT: &str = "a text here is not UTF-8, so JavaScript has no string for it";
/// What a door gives back besides a stop: a failure of the function, and an error of JavaScript that went through it.
const FAILED: u32 = 0xfe00_0000;
const THROWN: u32 = 0xff00_0000;

/// An argument as the library takes it: a word, or where something lies and how many there are.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Arg {
    pub v: u64,
    pub n: u64,
}

/// Memory for things that are written out for a call. It is kept for the next one, as long as it is not much.
#[derive(Default)]
pub struct Pad(Vec<u128>);

impl Pad {
    /// Room for so many bytes, with what is there still in it. Nothing is said about the rest.
    pub fn room(&mut self, bytes: usize) -> *mut u8 {
        let want = bytes.div_ceil(16).max(1);
        if want > self.0.capacity() {
            let had = self.0.capacity();
            unsafe { self.0.set_len(had) };                 // so that growing takes everything along
            self.0.reserve_exact(want.max(had * 2) - had);
        }
        self.0.as_mut_ptr() as *mut u8
    }
    fn trim(&mut self) {
        const KEPT: usize = 1 << 16;                        // a megabyte for each argument
        if self.0.capacity() > KEPT {
            self.0 = Vec::new();
        }
    }
}

struct Scratch {
    args: Vec<Arg>,
    looks: Vec<Look>,
    laid: Vec<Laid>,
    pads: Vec<Pad>,
    out: Pad,
    way: Way,
    room: Room,
    tables: Vec<Vec<u64>>,
    flat: bool,                                             // did columns have to become records?
    copied: Vec<(Value, Kind, Arg)>,                        // arrays that may change and could not be lent as they lie
    next: *mut Scratch,                                     // another one that nobody uses
}

impl Default for Scratch {
    fn default() -> Self {
        Scratch { args: vec![], looks: vec![], laid: vec![], pads: vec![], out: Pad::default(), way: Way::default(), room: Room::default(), tables: vec![], flat: false, copied: vec![], next: std::ptr::null_mut() }
    }
}

// A few for each thread. A call takes one from here and puts it back, so a call inside of a call gets another one. The pointer alone has nothing to
// clean up, and so it takes no time to ask for it. The value beside it cleans up when the thread ends.
thread_local! {
    static SCRATCH: Cell<*mut Scratch> = const { Cell::new(std::ptr::null_mut()) };
    static OWNER: Owner = const { Owner };
}
struct Owner;
impl Drop for Owner {
    fn drop(&mut self) {
        let mut p = SCRATCH.replace(std::ptr::null_mut());
        while !p.is_null() {
            p = unsafe { Box::from_raw(p) }.next;
        }
    }
}

/// Which way the last call went, for the tests and the clock: did it read objects in place, and how many arguments took the slow way?
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Way {
    pub in_place: bool,
    pub slow: u32,
}
pub fn way() -> Way {
    let s = SCRATCH.get();
    if s.is_null() { Way::default() } else { unsafe { (*s).way } }
}

/// One call, from values to a value or something to throw.
pub fn call(vm: &mut Vm, f: &'static Function, args: &[Value]) -> Result<Value, Value> {
    with_scratch::<true>(vm, f, args)
}

/// The same without the quick pass. Nobody can see a difference but on a clock, and the tests look for one.
pub fn call_slowly(vm: &mut Vm, f: &'static Function, args: &[Value]) -> Result<Value, Value> {
    with_scratch::<false>(vm, f, args)
}

fn with_scratch<const QUICK: bool>(vm: &mut Vm, f: &'static Function, args: &[Value]) -> Result<Value, Value> {
    let mut p = SCRATCH.get();
    if p.is_null() {
        p = scratch();
    }
    let s = unsafe { &mut *p };
    SCRATCH.set(s.next);
    if s.pads.len() < f.takes.len() {
        larger(s, f.takes.len());
    }
    let gave = run::<QUICK>(vm, f, args, s);
    s.next = SCRATCH.get();
    SCRATCH.set(p);
    gave
}

#[cold]
fn scratch() -> *mut Scratch {
    let _ = OWNER.try_with(|_| ());
    Box::into_raw(Box::<Scratch>::default())
}
#[cold]
fn larger(s: &mut Scratch, n: usize) {
    s.args.resize(n, Arg::default());
    s.looks.resize_with(n, Look::default);
    s.laid.resize(n, Laid::default());
    s.pads.resize_with(n, Pad::default);
    s.tables.resize_with(n, Vec::new);
}

/// Look at the arguments, and say which door to take.
fn arguments<const QUICK: bool>(vm: &Vm, f: &'static Function, args: &[Value], s: &mut Scratch) -> Result<about::Door, (usize, No)> {
    let copy = !f.asks.is_empty();                          // while JavaScript runs in the middle, it could change what it has lent
    let (mut by_columns, mut any) = (f.by_columns.is_some(), false);
    (s.way, s.flat) = (Way { in_place: f.in_place.is_some(), slow: 0 }, false);
    let last = f.takes.iter().rposition(|p| p.edit && !matches!(p.kind, Kind::Held(_)));
    if let Some(last) = last && (f.takes.len() > 1 || f.takes[0].columns) {
        let (mut spots, reader) = (vec![], Reader::new(vm, &mut s.room));
        for (i, p) in f.takes.iter().enumerate().filter(|(_, p)| p.edit || matches!(p.kind, Kind::List(_) | Kind::Text)) {
            reader.spots(args.get(i).copied().unwrap_or(Value::UNDEFINED), p.name, p.edit, &mut spots).map_err(|e| (last, e))?;
        }
    }
    for (i, p) in f.takes.iter().enumerate() {
        let v = args.get(i).copied().unwrap_or(Value::UNDEFINED);
        let mut done = false;
        if matches!(p.kind, Kind::Held(_)) {
            continue;                                       // last, as in every other host
        }
        if p.columns && !(p.laid && quick::is_array(vm, v)) {
            let mut reader = Reader::new(vm, &mut s.room);
            if reader.is_columns(v) {
                let Kind::List(Kind::Record(r)) = p.kind else { unreachable!("only records have columns") };
                let had = if QUICK && !copy { quick::columns(vm, v, r, p.edit, &mut s.looks[i], &mut s.tables[i]) } else { None };
                s.args[i] = match had {
                    Some(a) => a,
                    None => {
                        s.way.slow += 1;
                        reader.columns(v, r, p.edit, copy, &mut s.tables[i], &mut s.copied).map_err(|e| (i, e))?
                    }
                };
                (any, s.way.in_place) = (true, false);
                s.laid[i].cage = std::ptr::null();
                continue;
            }
            by_columns = false;
            s.tables[i].clear();
            if p.edit {
                let Kind::List(Kind::Record(r)) = p.kind else { unreachable!("only records have columns") };
                return Err((i, read::no::<()>(vm, v, format!("columns of {}", r.name)).unwrap_err()));
            }
        } else if p.columns {
            by_columns = false;
            s.tables[i].clear();
        }
        if p.edit {
            let (k, only) = match p.kind { Kind::List(k) => (*k, None), Kind::Array(k, n) => (*k, Some(n)), k => (k, None) };
            s.args[i] = match quick::lent(vm, v, k, true).filter(|a| QUICK && !copy && only.is_none_or(|n| n as u64 == a.n)) {
                Some(a) => a,
                None => {
                    s.way.slow += 1;
                    let a = Reader::new(vm, &mut s.room).lend(v, k, only, &Reader::lendable(k, only)).map_err(|e| (i, e))?;
                    s.copied.push((v, k, a));
                    a
                }
            };
            continue;
        }
        if QUICK && !copy {
            done = if p.laid {
                quick::lay(vm, v, p.kind, &mut s.looks[i], &mut s.laid[i])
            } else {
                quick::take(vm, v, p.kind, &mut s.looks[i], &mut s.laid[i], &mut s.pads[i]).map(|a| s.args[i] = a).is_some()
            };
        }
        if !done {
            s.way.slow += 1;
            s.way.in_place &= !p.laid;
            s.args[i] = Reader::new(vm, &mut s.room).take(v, p.kind, p.columns).map_err(|e| (i, e))?;
            if p.laid {
                s.laid[i].cage = std::ptr::null();          // it is written out already
            }
        }
    }
    for (i, p) in f.takes.iter().enumerate() {
        if let Kind::Held(c) = p.kind {
            let v = args.get(i).copied().unwrap_or(Value::UNDEFINED);
            let it = held::find(vm, v, c, p.edit).map_err(|e| (i, e))?;
            if let Some((_, q)) = f.takes[..i].iter().enumerate().find(|(j, q)| q.kind == p.kind && (p.edit || q.edit) && s.args[*j].v == it) {
                return Err((i, No::new(format!("this is the same as {}, and one of them may change", q.name))));
            }
            s.args[i] = Arg { v: it, n: 0 };
        }
    }
    if any && by_columns {
        return Ok(f.by_columns.unwrap());
    }
    if any {
        s.flat = true;
        for (i, p) in f.takes.iter().enumerate().filter(|(i, p)| p.columns && !s.tables[*i].is_empty()) {
            let Kind::List(Kind::Record(r)) = p.kind else { unreachable!("only records have columns") };
            let n = s.args[i].n as usize;
            let out = s.room.give(n * r.size);
            read::flat(r, &s.tables[i], n, out);
            s.args[i].v = out as u64;
        }
    }
    if s.way.in_place && let Some(entry) = f.in_place {
        for (i, _) in f.takes.iter().enumerate().filter(|(_, p)| p.laid) {
            s.args[i] = Arg { v: &s.laid[i] as *const Laid as u64, n: 0 };
        }
        return Ok(entry);
    }
    for (i, p) in f.takes.iter().enumerate().filter(|(_, p)| p.laid) {
        if !s.laid[i].cage.is_null() {
            s.args[i] = quick::write(p.kind, &s.laid[i], &mut s.pads[i]);
        }
    }
    Ok(f.flat)
}

/// Most calls: all arguments are what they usually are, and there is nothing to change, to hold or to ask. `None` if one of them is something else.
#[inline]
fn at_once(vm: &mut Vm, f: &'static Function, args: &[Value], s: &mut Scratch) -> Option<Result<Value, Value>> {
    let mut by_columns = None;
    s.way = Way { in_place: f.in_place.is_some(), slow: 0 };
    for (i, p) in f.takes.iter().enumerate() {
        let v = args.get(i).copied().unwrap_or(Value::UNDEFINED);
        if p.laid && !quick::lay(vm, v, p.kind, &mut s.looks[i], &mut s.laid[i]) {
            by_columns = Some(f.by_columns.filter(|_| f.takes.iter().filter(|p| p.columns).count() == 1)?);
            let Kind::List(Kind::Record(r)) = p.kind else { return None };
            s.args[i] = quick::columns(vm, v, r, false, &mut s.looks[i], &mut s.tables[i])?;
        } else if !p.laid {
            s.args[i] = quick::take(vm, v, p.kind, &mut s.looks[i], &mut s.laid[i], &mut s.pads[i])?;
        }
    }
    let entry = match f.in_place.filter(|_| by_columns.is_none()) {
        Some(entry) => {
            for (i, _) in f.takes.iter().enumerate().filter(|(_, p)| p.laid) {
                s.args[i] = Arg { v: &s.laid[i] as *const Laid as u64, n: 0 };
            }
            entry
        }
        None => {
            s.way.in_place = false;
            by_columns.unwrap_or(f.flat)
        }
    };
    let out = s.out.room(f.out_size);
    let code = unsafe { entry(s.args.as_ptr(), out) };
    s.pads.iter_mut().for_each(Pad::trim);
    Some(match code {
        0 => back::give(vm, f.gives, out).map_err(|_| Value::UNDEFINED),        // a plain function gives no text, so only memory can be missing
        _ => Err(stopped(vm, f, code)),
    })
}

#[cold]
fn stopped(vm: &mut Vm, f: &Function, code: u32) -> Value {
    let proto = vm.roots.intrinsics.error_proto;
    vm.make_error_with_proto(proto, "Error", &f.words.stop(code))
}

fn run<const QUICK: bool>(vm: &mut Vm, f: &'static Function, args: &[Value], s: &mut Scratch) -> Result<Value, Value> {
    if vm.memory_exhausted() || vm.heap.is_corrupt() {
        return Err(Value::UNDEFINED);
    }
    if QUICK && f.plain && let Some(gave) = at_once(vm, f, args, s) {
        return gave;
    }
    let entry = match arguments::<QUICK>(vm, f, args, s) {
        Ok(entry) => entry,
        Err((i, e)) => {
            s.copied.clear();
            s.pads.iter_mut().for_each(Pad::trim);
            s.room.over();
            let p = &f.takes[i];
            return Err(vm.make_type_error(&if e.whole { format!("{}: {}", f.name, e.what) } else { format!("{}: {}{}: {}", f.name, p.name, e.path, e.what) }));
        }
    };
    let out = s.out.room(f.out_size);
    let given = &args[..args.len().min(f.takes.len())];
    let top = if f.asks.is_empty() { 0 } else { vm.push_root(Value::UNDEFINED) };
    let code = if f.asks.is_empty() {
        unsafe { entry(s.args.as_ptr(), out) }
    } else {
        for (v, ..) in &s.copied {
            vm.push_root(*v);                               // the collector may run now, and these are for later
        }
        let js = args.get(f.takes.len()).copied().unwrap_or(Value::UNDEFINED);
        for v in given {
            vm.push_root(*v);
        }
        let mine = vm.push_root(js);
        let roots = match asks::look(vm, f, js) {
            Ok(roots) => roots,
            Err(e) => {
                s.copied.clear();
                s.room.over();
                vm.pop_roots(top);
                return Err(vm.make_type_error(&format!("{}: js: {}", f.name, e.what)));
            }
        };
        let busy = |vm: &mut Vm, on| {
            for (i, p) in f.takes.iter().enumerate().filter(|(_, p)| matches!(p.kind, Kind::Held(_))) {
                held::busy(vm, vm.root_at(mine - given.len() + i), p.edit, on);
            }
        };
        busy(vm, true);
        let args = s.args.as_ptr();
        let code = asks::during(vm, f, roots, || unsafe { entry(args, out) });
        busy(vm, false);
        for (n, c) in s.copied.iter_mut().enumerate() {
            c.0 = vm.root_at(top + 1 + n);
        }
        code
    };
    let end = finish(vm, f, given, s, code, out, top);
    s.copied.clear();
    s.pads.iter_mut().for_each(Pad::trim);
    s.room.over();
    if !f.asks.is_empty() {
        vm.pop_roots(top);
    }
    end
}

/// What is left to do after a call: what was copied for a change goes back, also after a stop, and what came out becomes a value.
fn finish(vm: &mut Vm, f: &'static Function, given: &[Value], s: &mut Scratch, code: u32, out: *const u8, top: usize) -> Result<Value, Value> {
    for (i, p) in f.takes.iter().enumerate().filter(|(i, p)| s.flat && p.edit && p.columns && !s.tables[*i].is_empty()) {
        if let Kind::List(Kind::Record(r)) = p.kind {
            read::unflat(r, &s.tables[i], s.args[i].n as usize, s.args[i].v as *const u8);
        }
    }
    let lost = s.copied.iter().fold(None, |lost, (v, k, a)| lost.or(read::back(vm, *v, *k, *a).err()));
    let failed = code >= FAILED;
    if code != 0 && !failed {                               // a stop in the middle of a change leaves what JavaScript holds half done, so it ends
        end_edited(vm, f, given, top, s.copied.len());
    }
    if code >= THROWN {
        end_edited(vm, f, given, top, s.copied.len());
        return Err(asks::thrown(vm, f, top + 1 + s.copied.len() + given.len() + 1));
    }
    if failed {
        let sum = f.fails.unwrap();
        let why = sum.cases.get((code - FAILED) as usize).map_or("", |c| c.0);
        return Err(fault(vm, sum.name, why).unwrap_or(Value::UNDEFINED));
    }
    if code != 0 {
        return Err(stopped(vm, f, code));
    }
    if let Some(Kind::Held(c)) = f.gives {
        return held::hold(vm, c, unsafe { (out as *const u64).read() }).ok_or(Value::UNDEFINED);
    }
    let got = back::give(vm, f.gives, out);
    if f.gives.is_some_and(Kind::owns) {
        unsafe { (f.lib.get().unwrap().done)() };
    }
    match (got, lost) {
        (Err(back::Bad::Memory), _) => Err(Value::UNDEFINED),
        (Err(back::Bad::Text), _) => Err(vm.make_type_error(&format!("{}: {NO_TEXT}", f.name))),
        (_, Some(why)) => Err(vm.make_type_error(why)),
        (Ok(v), None) => Ok(v),
    }
}

fn end_edited(vm: &mut Vm, f: &Function, given: &[Value], top: usize, copied: usize) {
    for (i, _) in f.takes.iter().enumerate().filter(|(_, p)| p.edit && matches!(p.kind, Kind::Held(_))) {
        let v = if f.asks.is_empty() { given[i] } else { vm.root_at(top + 1 + copied + i) };
        let _ = held::end(vm, v);
    }
}

fn fault(vm: &mut Vm, name: &str, why: &str) -> Option<Value> {
    let proto = vm.roots.intrinsics.error_proto;
    let e = vm.make_error_with_proto(proto, name, why);
    let mut scope = vm.root_scope();
    let e = scope.root(e);
    let v = scope.vm().alloc_str(why).ok()?;
    let v = scope.root(Value::from_string(v));
    let atom = scope.vm().try_intern_atom("why").ok()?;
    let (to, v) = (scope.get_ptr(e), scope.get(v));
    put_own_prop_unchecked(scope.vm(), to, atom, v).ok()?;
    Some(scope.get(e))
}

// Ibex calls a function by a number of 15 bits. Every function of every library has one, and keeps it as long as the process lives.
const MOST: usize = 1 << 15;
static TABLE: [AtomicPtr<Does>; MOST] = [const { AtomicPtr::new(std::ptr::null_mut()) }; MOST];
static USED: AtomicUsize = AtomicUsize::new(0);

/// What stands behind a function that JavaScript can call.
enum Does {
    Call(&'static Function),
    New(&'static Class),
    End,
}

fn dispatch(vm: &mut Vm, _this: Value, args: &[Value], op: u16) -> Result<Value, Value> {
    let first = args.first().copied().unwrap_or(Value::UNDEFINED);
    match unsafe { TABLE[op as usize].load(Ordering::Acquire).as_ref() } {
        Some(Does::Call(f)) => call(vm, f, args),
        Some(Does::New(c)) => held::hold(vm, c, unsafe { (c.make)(c.size) }).ok_or(Value::UNDEFINED),
        Some(Does::End) => held::end(vm, first).map(|_| Value::UNDEFINED).map_err(|why| vm.make_type_error(&why)),
        None => Err(vm.make_type_error("there is no such function in a Laser library")),
    }
}

/// An object with the functions of a library, for this Ibex: the ones of the program, and for each thing that JavaScript holds `$new_NAME`. The
/// `.mjs` that `laser.py build --js` wrote makes classes of those.
pub fn install(vm: &mut Vm, lib: &'static Library) -> Result<Value, Value> {
    let fail = |_| Value::UNDEFINED;
    let id = register_external_native(vm, dispatch);
    let first = lib.number.load(Ordering::Acquire);
    let first = if first != usize::MAX { first } else { number(vm, lib)? };
    let mut scope = vm.root_scope();
    let proto = scope.vm().roots.intrinsics.object_proto;
    let all = alloc_object_with_proto(scope.vm(), proto, 16).map_err(fail)?;
    let all = scope.root(Value::from_object(all));
    for (i, (name, _)) in does(lib).enumerate() {
        let made = alloc_external_native_method(scope.vm(), name, id, (first + i) as u16).map_err(fail)?;
        let made = scope.root(Value::from_object(made));
        let atom = scope.vm().try_intern_atom(name).map_err(fail)?;
        let (to, what) = (scope.get_ptr(all), scope.get(made));
        put_own_prop_unchecked(scope.vm(), to, atom, what).map_err(fail)?;
    }
    Ok(scope.get(all))
}

/// Make a library known as `globalThis.laser[name]`, where the `.mjs` of that name looks for it.
pub fn add(vm: &mut Vm, name: &str, lib: &'static Library) -> Result<(), Value> {
    let fail = |_| Value::UNDEFINED;
    let made = install(vm, lib)?;
    let mut scope = vm.root_scope();
    let made = scope.root(made);
    let mut all = scope.vm().get_global("laser");
    if !all.is_object() {
        let proto = scope.vm().roots.intrinsics.object_proto;
        all = Value::from_object(alloc_object_with_proto(scope.vm(), proto, 4).map_err(fail)?);
        scope.vm().set_global("laser", all).map_err(|_| Value::UNDEFINED)?;
        all = scope.vm().get_global("laser");
    }
    let all = scope.root(all);
    let atom = scope.vm().try_intern_atom(name).map_err(fail)?;
    let (to, v) = (scope.get_ptr(all), scope.get(made));
    put_own_prop_unchecked(scope.vm(), to, atom, v).map_err(fail)
}

fn does(lib: &'static Library) -> impl Iterator<Item = (&'static str, Does)> {
    lib.functions.iter().map(|f| (f.name, Does::Call(f))).chain(lib.classes.iter().map(|c| (c.new_name, Does::New(c)))).chain([("$end", Does::End)])
}

/// The same library has the same numbers in each Ibex.
fn number(vm: &mut Vm, lib: &'static Library) -> Result<usize, Value> {
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _held = ONE_AT_A_TIME.lock();
    let (known, first) = (lib.number.load(Ordering::Acquire), USED.load(Ordering::Acquire));
    if known != usize::MAX {
        return Ok(known);
    }
    let all: Vec<_> = does(lib).collect();
    let n = all.len();
    if first + n > MOST {
        return Err(vm.make_range_error("there are more functions in Laser libraries than Ibex has numbers for"));
    }
    for (i, (_, d)) in all.into_iter().enumerate() {
        TABLE[first + i].store(Box::into_raw(Box::new(d)), Ordering::Release);
    }
    USED.store(first + n, Ordering::Release);
    lib.number.store(first, Ordering::Release);
    Ok(first)
}

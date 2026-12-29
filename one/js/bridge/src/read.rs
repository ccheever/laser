//! What JavaScript handed over, into the memory of a library, for every type. This says what is right and, if something is not, what and where.
//!
//! It reads data and runs nothing: no getter, no proxy, no conversion. While it looks around nothing in the heap moves, so what `quick` has
//! lent stays where it is. `r/js_glue.py` does the same for Node and browsers in JavaScript, with the same words, and `r/tests/js` holds the
//! two against each other. LLP 0068.012 has the rules.
use crate::about::Field;
use crate::quick::{bits, typed};
use crate::{Arg, Kind, Record, Sum};
use ibex_heap::{ArrayBufferCell, ArrayCell, CellHeader, CellKind, CollectionCell, FLAG_AB_SHARED, ObjectCell, TypedArrayCell, TypedArrayKind};
use ibex_value::{HeapPtr32, Value};
use ibex_vm::Vm;
use ibex_vm::array::{array_get, array_has, array_len};
use ibex_vm::object::read_own_slot;
use ibex_vm::shape::PROP_ACCESSOR;
use std::rc::Rc;

/// What is wrong, and where in the argument. With `whole`, the text names the arguments itself.
#[derive(Debug)]
pub struct No {
    pub what: String,
    pub path: String,
    pub whole: bool,
}

impl No {
    pub fn new(what: impl Into<String>) -> No {
        No { what: what.into(), path: String::new(), whole: false }
    }
    pub fn at(mut self, step: impl AsRef<str>) -> No {
        self.path.insert_str(0, step.as_ref());
        self
    }
}

pub fn no<T>(vm: &Vm, v: Value, wanted: impl AsRef<str>) -> Result<T, No> {
    Err(No::new(format!("expected {}, found {}", wanted.as_ref(), named(vm, v))))
}
const GETTER: &str = "this is worked out by a getter, and none runs in Ibex. { ...it } has what it gives";
const GONE: &str = "the memory of this typed array is gone, or shorter than it was";
const HALF: &str = "this string has half of a letter in it, which UTF-8 cannot say";
const SHARED: &str = "this memory is shared, so somebody else could write to it at the same time";

#[inline]
pub fn kind_of(vm: &Vm, v: Value) -> Option<(CellKind, HeapPtr32)> {
    let p = v.as_ptr().filter(|p| v.is_object() && !p.is_null())?;
    Some((unsafe { *(vm.heap.ptr_to_raw(p) as *const CellHeader) }.kind()?, p))
}

/// A few words for a value that was not expected.
pub fn named(vm: &Vm, v: Value) -> String {
    if let Some(n) = v.as_f64() {
        return if n == 0.0 && n.is_sign_negative() { "-0".into() } else { ibex_vm::string::js_f64_to_string(n) };
    }
    if v.is_bigint() {
        return ibex_vm::bigint::bigint_to_string(vm, v.as_ptr().unwrap(), 10) + "n";
    }
    if v.is_string() {
        let (raw, wide, n, _) = unsafe { ibex_vm::string::string_parts(&vm.heap, v.as_ptr().unwrap()) };
        let units: Vec<u16> = if wide { raw.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect() } else { raw.iter().map(|b| *b as u16).collect() };
        return if n > 40 { "a long string".into() } else { String::from_utf16(&units).map_or("a string with half of a letter in it".into(), |s| format!("'{s}'")) };
    }
    if let Some(b) = v.as_bool() {
        return b.to_string();
    }
    match kind_of(vm, v) {
        Some((CellKind::TypedArray, p)) => typed_kind(vm, p).map_or("a typed array".into(), |k| format!("{k:?}Array")),
        Some((CellKind::Array, _)) => "an array".into(),
        Some((CellKind::Closure | CellKind::NativeFn, _)) => "a function".into(),
        Some((CellKind::Proxy, _)) => "a proxy".into(),
        Some(_) => "an object".into(),
        None if v.is_null() => "null".into(),
        None if v.is_symbol() => "a symbol".into(),
        None => "undefined".into(),
    }
}

/// A number or a boolean, if it is one that fits. False for all else, and for bigints.
#[inline]
fn word(v: Value, k: Kind, out: *mut u8) -> bool {
    macro_rules! whole {
        ($t:ty) => {{
            let Some(n) = v.as_f64() else { return false };
            let x = n as $t;
            unsafe { (out as *mut $t).write_unaligned(x) };
            x as f64 == n && (x != 0 || n.is_sign_positive())
        }};
    }
    match k {
        Kind::Bool => v.as_bool().map(|b| unsafe { out.write(b as u8) }).is_some(),
        Kind::U8 => whole!(u8),
        Kind::U16 => whole!(u16),
        Kind::U32 => whole!(u32),
        Kind::I8 => whole!(i8),
        Kind::I16 => whole!(i16),
        Kind::I32 => whole!(i32),
        Kind::F32 => v.as_f64().map(|n| unsafe { (out as *mut f32).write_unaligned(f64::from_bits(bits(k, n)) as f32) }).is_some(),
        Kind::F64 => v.as_f64().map(|n| unsafe { (out as *mut u64).write_unaligned(bits(k, n)) }).is_some(),
        _ => false,
    }
}

fn wanted(k: Kind) -> &'static str {
    match k {
        Kind::U8 => "a whole number from 0 to 255",
        Kind::U16 => "a whole number from 0 to 65535",
        Kind::U32 => "a whole number from 0 to 4294967295",
        Kind::I8 => "a whole number from -128 to 127",
        Kind::I16 => "a whole number from -32768 to 32767",
        Kind::I32 => "a whole number from -2147483648 to 2147483647",
        Kind::U64 => "a bigint from 0 to 2n ** 64n - 1n",
        Kind::I64 => "a bigint from -(2n ** 63n) to 2n ** 63n - 1n",
        Kind::Bool => "true or false",
        Kind::Text => "a string",
        _ => "a number",
    }
}

fn array_name(k: Kind) -> Option<String> {
    typed(k).or((k == Kind::Bool).then_some(TypedArrayKind::Uint8)).map(|t| format!("a {t:?}Array"))
}

/// What a list may be, for whoever handed over something else.
fn list_of(k: Kind, columns: bool) -> String {
    let words = match k {
        Kind::U8 => "whole numbers",
        Kind::Bool => "booleans",
        Kind::Text => "strings",
        Kind::U64 | Kind::I64 => "bigints",
        Kind::Record(r) => r.name,
        Kind::Sum(s) => s.name,
        Kind::List(_) | Kind::Array(..) => "arrays",
        _ => "numbers",
    };
    let typed = array_name(k).map_or(String::new(), |a| format!(", or {a}"));
    format!("an array of {words}{typed}{}{}", if k == Kind::U8 { " or a string" } else { "" }, if columns { format!(", or columns of {words}") } else { String::new() })
}

/// Memory for what a call is given. Nothing in it moves until the call is over.
#[derive(Default)]
pub struct Room {
    parts: Vec<Vec<u128>>,
    used: usize,                                            // of the last part
}

impl Room {
    pub fn give(&mut self, bytes: usize) -> *mut u8 {
        let n = bytes.div_ceil(16).max(1);
        if self.parts.last().is_none_or(|p| p.capacity() - self.used < n) {
            self.parts.push(Vec::with_capacity(n.max(4096)));
            self.used = 0;
        }
        let at = self.used;
        self.used += n;
        unsafe { self.parts.last_mut().unwrap().as_mut_ptr().add(at) as *mut u8 }
    }
    /// The same with zeros in it, because a record has nothing else between its fields.
    pub fn empty(&mut self, bytes: usize) -> *mut u8 {
        let out = self.give(bytes);
        unsafe { out.write_bytes(0, bytes) };
        out
    }
    /// The call is over. A small part stays for the next one.
    pub fn over(&mut self) {
        if self.used > 0 {
            self.parts.truncate(1);
            if self.parts[0].capacity() > 1 << 16 {
                self.parts.clear();
            }
            self.used = 0;
        }
    }
}

/// Where the fields of a record are in objects of one shape, so that a list of them looks for names only once.
struct Seen {
    fields: *const Field,
    shape: u32,
    slots: Rc<[u32]>,
}

pub struct Reader<'a> {
    pub vm: &'a Vm,
    pub room: &'a mut Room,
    seen: Vec<Seen>,
    last: usize,
}

impl<'a> Reader<'a> {
    pub fn new(vm: &'a Vm, room: &'a mut Room) -> Self {
        Reader { vm, room, seen: vec![], last: 0 }
    }

    /// An argument that nobody may change.
    pub fn take(&mut self, v: Value, k: Kind, columns: bool) -> Result<Arg, No> {
        match k {
            Kind::List(k) => self.list(v, *k, columns).map(|(p, n)| Arg { v: p as u64, n: n as u64 }),
            Kind::Text => self.text(v).map(|(p, n)| Arg { v: p as u64, n: n as u64 }),
            Kind::Record(_) | Kind::Array(..) => self.whole(v, k),
            Kind::Sum(s) if !s.flat => self.whole(v, k),
            Kind::F32 => match v.as_f64() {                 // handed over as an f64
                Some(n) => Ok(Arg { v: bits(k, n), n: 0 }),
                None => no(self.vm, v, wanted(k)),
            },
            _ => {
                let mut x = 0u64;
                self.put(v, k, &mut x as *mut u64 as *mut u8)?;
                let x = match k { Kind::I8 => x as i8 as u64, Kind::I16 => x as i16 as u64, Kind::I32 => x as i32 as u64, _ => x };
                Ok(Arg { v: x, n: 0 })
            }
        }
    }
    fn whole(&mut self, v: Value, k: Kind) -> Result<Arg, No> {
        let at = self.room.empty(k.size());
        self.put(v, k, at)?;
        Ok(Arg { v: at as u64, n: 0 })
    }

    /// One value, to where it goes.
    #[inline]
    pub fn put(&mut self, v: Value, k: Kind, out: *mut u8) -> Result<(), No> {
        if word(v, k, out) { Ok(()) } else { self.put_more(v, k, out) }
    }
    fn put_more(&mut self, v: Value, k: Kind, out: *mut u8) -> Result<(), No> {
        macro_rules! write {
            ($t:ty, $x:expr) => { unsafe { (out as *mut $t).write_unaligned($x) } };
        }
        match k {
            Kind::U64 | Kind::I64 => write!(u64, self.big(v, k)?),
            Kind::Text => {
                let (p, n) = self.text(v)?;
                self.list_at(out, p, n);
            }
            Kind::List(inner) => {
                let (p, n) = self.list(v, *inner, false)?;
                self.list_at(out, p, n);
            }
            Kind::Array(inner, n) => return self.array(v, *inner, n, out),
            Kind::Record(r) => {
                let p = self.object(v, r.name)?;
                return self.fields(p, v, &r.fields, out);
            }
            Kind::Sum(s) => return self.sum(v, s, out),
            Kind::Held(c) => return no(self.vm, v, format!("a {}", c.name)),
            _ => return no(self.vm, v, wanted(k)),          // `word` did not want it
        }
        Ok(())
    }
    /// A list as a library has one. No room says that it is only lent, so nobody gives this memory back.
    fn list_at(&self, out: *mut u8, p: *const u8, n: usize) {
        unsafe {
            (out as *mut u64).write_unaligned(p as u64);
            (out as *mut u64).add(1).write_unaligned(n as u32 as u64);
        }
    }

    fn big(&self, v: Value, k: Kind) -> Result<u64, No> {
        let Some(p) = v.as_ptr().filter(|_| v.is_bigint()) else { return no(self.vm, v, wanted(k)) };
        let x = ibex_vm::bigint::read_bigint(self.vm, p);
        let size = x.limbs.iter().rev().take(4).fold(0i128, |all, w| all << 32 | *w as i128);
        let size = if x.limbs.len() > 3 { i128::MAX } else if x.neg { -size } else { size };
        let (low, high) = if k == Kind::U64 { (0, u64::MAX as i128) } else { (i64::MIN as i128, i64::MAX as i128) };
        if size < low || size > high { no(self.vm, v, wanted(k)) } else { Ok(size as u64) }
    }

    /// A string as UTF-8.
    fn text(&mut self, v: Value) -> Result<(*const u8, usize), No> {
        let Some(p) = v.as_ptr().filter(|p| v.is_string() && !p.is_null()) else { return no(self.vm, v, wanted(Kind::Text)) };
        let (raw, wide, _, _) = unsafe { ibex_vm::string::string_parts(&self.vm.heap, p) };
        let out = self.room.give(if wide { raw.len() / 2 * 3 } else { raw.len() * 2 });
        let mut n = 0;
        let mut put = |c: char| n += c.encode_utf8(unsafe { std::slice::from_raw_parts_mut(out.add(n), c.len_utf8()) }).len();
        if !wide {
            raw.iter().for_each(|b| put(*b as char));
        } else {
            for c in char::decode_utf16(raw.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c))) {
                put(c.map_err(|_| No::new(HALF))?);
            }
        }
        Ok((out, n))
    }

    // Objects and their fields.
    fn object(&self, v: Value, name: &str) -> Result<HeapPtr32, No> {
        match kind_of(self.vm, v) {
            Some((k, p)) if !matches!(k, CellKind::Closure | CellKind::NativeFn | CellKind::Proxy) => Ok(p),
            _ => no(self.vm, v, format!("an object, a {name}")),
        }
    }
    fn fields(&mut self, p: HeapPtr32, v: Value, all: &'static [Field], out: *mut u8) -> Result<(), No> {
        let head = unsafe { *(self.vm.heap.ptr_to_raw(p) as *const CellHeader) };
        let known = (head.kind() == Some(CellKind::Object)).then(|| self.slots(head.extra, all)).flatten();
        for (i, f) in all.iter().enumerate() {
            let x = match &known {
                Some(slots) => read_own_slot(self.vm, p, slots[i]),
                None => self.get(v, f.name).map_err(|e| e.at(f.name).at("."))?,
            };
            self.put(x, f.kind, unsafe { out.add(f.at) }).map_err(|e| e.at(f.name).at("."))?;
        }
        Ok(())
    }
    /// If objects of this shape have all of these fields themselves, as data: where. Whoever asks holds on to that, because a record in a field
    /// may bring so many shapes that all are forgotten.
    #[inline]
    fn slots(&mut self, shape: u32, all: &'static [Field]) -> Option<Rc<[u32]>> {
        if let Some(s) = self.seen.get(self.last).filter(|s| s.shape == shape && std::ptr::eq(s.fields, all.as_ptr()) && !s.slots.is_empty()) {
            return Some(s.slots.clone());                   // as the one before
        }
        self.last = self.look_for(shape, all)?;
        Some(self.seen[self.last].slots.clone())
    }
    fn look_for(&mut self, shape: u32, all: &'static [Field]) -> Option<usize> {
        if self.vm.shapes.is_dict(shape) {
            return None;
        }
        if let Some(at) = self.seen.iter().position(|s| s.shape == shape && std::ptr::eq(s.fields, all.as_ptr())) {
            return (!self.seen[at].slots.is_empty() || all.is_empty()).then_some(at);
        }
        let mut slots = Vec::with_capacity(all.len());
        for f in all {
            match self.vm.roots.atoms.lookup(f.name).and_then(|a| self.vm.shapes.lookup(shape, a)).filter(|d| d.attrs & PROP_ACCESSOR == 0) {
                Some(d) => slots.push(d.slot),
                None => {
                    slots.clear();
                    break;
                }
            }
        }
        if self.seen.len() > 16 {
            self.seen.clear();
        }
        self.seen.push(Seen { fields: all.as_ptr(), shape, slots: slots.into() });
        self.look_for(shape, all)
    }

    /// What JavaScript would read for this name, as long as that is data: in the object itself, or in what it inherits from.
    fn get(&self, v: Value, name: &str) -> Result<Value, No> {
        let vm = self.vm;
        let Some(atom) = vm.roots.atoms.lookup(name) else { return Ok(Value::UNDEFINED) };
        let mut now = v;
        for _ in 0..10_000 {                                // nobody has so many, and a proxy could say it has
            let Some((kind, p)) = kind_of(vm, now) else { return Ok(Value::UNDEFINED) };
            let raw = vm.heap.ptr_to_raw(p);
            let own = match kind {
                CellKind::Proxy => return Err(No::new(GETTER)),
                CellKind::Object => p,
                CellKind::Array if name == "length" => return Ok(Value::from_f64(array_len(vm, p) as f64)),
                CellKind::Array => unsafe { (*(raw as *const ArrayCell)).props },
                CellKind::TypedArray => unsafe { (*(raw as *const TypedArrayCell)).props },
                CellKind::ArrayBuffer => unsafe { (*(raw as *const ArrayBufferCell)).props },
                CellKind::Map | CellKind::Set | CellKind::WeakMap | CellKind::WeakSet => unsafe { (*(raw as *const CollectionCell)).props },
                _ => HeapPtr32::NULL,
            };
            if !own.is_null() {
                let shape = unsafe { (*(vm.heap.ptr_to_raw(own) as *const ObjectCell)).header.extra };
                if let Some(d) = vm.shapes.lookup(shape, atom) {
                    return if d.attrs & PROP_ACCESSOR == 0 { Ok(read_own_slot(vm, own, d.slot)) } else { Err(No::new(GETTER)) };
                }
            }
            let next = ibex_vm::object::prototype_of(vm, now);
            if next.is_null() {
                return Ok(Value::UNDEFINED);
            }
            now = Value::from_object(next);
        }
        Ok(Value::UNDEFINED)
    }

    fn sum(&mut self, v: Value, s: &'static Sum, out: *mut u8) -> Result<(), No> {
        let which = |vm: &Vm, x: Value| {
            let name = ibex_seam::as_str_cow(vm, x).filter(|_| x.is_string());
            name.and_then(|name| s.cases.iter().position(|(n, _)| *n == name))
        };
        if s.flat {
            let Some(i) = which(self.vm, v) else { return no(self.vm, v, &s.wanted) };
            unsafe { (out as *mut u32).write_unaligned(i as u32) };
            return Ok(());
        }
        let p = self.object(v, s.name)?;
        let is = self.get(v, "is").map_err(|e| e.at(".is"))?;
        let Some(i) = which(self.vm, is) else { return no(self.vm, is, &s.wanted).map_err(|e: No| e.at(".is")) };
        unsafe { (out as *mut u32).write_unaligned(i as u32) };
        self.fields(p, v, &s.cases[i].1, out)
    }

    // Lists.
    fn list(&mut self, v: Value, k: Kind, columns: bool) -> Result<(*const u8, usize), No> {
        if let Some((CellKind::Array, p)) = kind_of(self.vm, v) {
            let (n, size) = (array_len(self.vm, p), k.size());
            if n * size > 1 << 26 && let Some(i) = (0..n).find(|i| !array_has(self.vm, p, *i)) {      // one with holes may say that it is longer than any memory
                return no(self.vm, Value::UNDEFINED, "something in each place").map_err(|e: No| e.at(format!("[{i}]")));
            }
            let out = if typed(k).is_some() { self.room.give(n * size) } else { self.room.empty(n * size) };
            let simple = unsafe { (*(self.vm.heap.ptr_to_raw(p) as *const ArrayCell)).props }.is_null();
            for i in 0..n {
                let x = if simple { Ok(array_get(self.vm, p, i)) } else { self.element(p, i) };       // one that is not there is undefined
                x.and_then(|x| self.put(x, k, unsafe { out.add(i * size) })).map_err(|e| e.at(format!("[{i}]")))?;
            }
            return Ok((out, n));
        }
        if k == Kind::U8 && v.is_string() {
            return self.text(v);
        }
        let what = list_of(k, columns);
        self.elements(v, k, None, &what)
    }
    fn element(&self, p: HeapPtr32, i: usize) -> Result<Value, No> {
        let props = unsafe { (*(self.vm.heap.ptr_to_raw(p) as *const ArrayCell)).props };
        if !props.is_null() {                               // here is what is not simply an element
            let shape = unsafe { (*(self.vm.heap.ptr_to_raw(props) as *const ObjectCell)).header.extra };
            if let Some(d) = self.vm.roots.atoms.lookup(&i.to_string()).and_then(|a| self.vm.shapes.lookup(shape, a)) && d.attrs & PROP_ACCESSOR != 0 {
                return Err(No::new(GETTER));
            }
        }
        Ok(if array_has(self.vm, p, i) { array_get(self.vm, p, i) } else { Value::UNDEFINED })
    }

    /// The elements of a typed array, copied, because somebody else may have a hold on this memory.
    fn elements(&mut self, v: Value, k: Kind, only: Option<usize>, what: &str) -> Result<(*const u8, usize), No> {
        let want = typed(k).or((k == Kind::Bool).then_some(TypedArrayKind::Uint8));
        let Some((CellKind::TypedArray, p)) = kind_of(self.vm, v).filter(|(_, p)| want.is_some() && typed_kind(self.vm, *p) == want) else { return no(self.vm, v, what) };
        let ta = unsafe { &*(self.vm.heap.ptr_to_raw(p) as *const TypedArrayCell) };
        let bytes = ibex_vm::typed_array::typed_array_effective_byte_len(self.vm, ta);
        if only.is_some_and(|n| n * k.size() != bytes) {
            return no(self.vm, v, what);
        }
        if ibex_vm::typed_array::is_typed_array_detached(self.vm, ta) {
            return Err(No::new(GONE));
        }
        let out = self.room.give(bytes);
        copy(self.vm, ta, out, bytes).ok_or(No::new(GONE))?;
        if k == Kind::Bool {
            bools(self.vm, out, bytes)?;
        }
        Ok((out, bytes / k.size()))
    }

    /// So many elements, side by side where they go.
    fn array(&mut self, v: Value, k: Kind, n: usize, out: *mut u8) -> Result<(), No> {
        let size = k.size();
        if typed(k).is_some() && matches!(kind_of(self.vm, v), Some((CellKind::TypedArray, _))) {
            let (from, _) = self.elements(v, k, Some(n), &format!("{} or an array with {n} elements", array_name(k).unwrap_or_default()))?;
            unsafe { out.copy_from_nonoverlapping(from, n * size) };
            return Ok(());
        }
        match kind_of(self.vm, v) {
            Some((CellKind::Array, p)) if array_len(self.vm, p) == n => {
                for i in 0..n {
                    self.element(p, i).and_then(|x| self.put(x, k, unsafe { out.add(i * size) })).map_err(|e| e.at(format!("[{i}]")))?;
                }
                Ok(())
            }
            _ => no(self.vm, v, format!("{}an array with {n} elements", typed(k).map_or(String::new(), |t| format!("a {t:?}Array or ")))),
        }
    }

    // What may change.
    /// A copy of a typed array that cannot be lent as it lies, or why it cannot be handed over at all.
    pub fn lend(&mut self, v: Value, k: Kind, only: Option<usize>, what: &str) -> Result<Arg, No> {
        let want = typed(k).or((k == Kind::Bool).then_some(TypedArrayKind::Uint8));
        let Some((_, p)) = kind_of(self.vm, v).filter(|(c, p)| *c == CellKind::TypedArray && typed_kind(self.vm, *p) == want) else { return no(self.vm, v, what) };
        let ta = unsafe { &*(self.vm.heap.ptr_to_raw(p) as *const TypedArrayCell) };
        if only.is_some_and(|n| n != ibex_vm::typed_array::typed_array_effective_len(self.vm, ta)) {
            return no(self.vm, v, what);
        }
        if shared(self.vm, ta) {
            return Err(No::new(SHARED));
        }
        if self.vm.heap.ept.is_readonly_buffer(ta.ept_handle) {
            return Err(No::new("this memory can only be read"));
        }
        let (p, n) = self.elements(v, k, None, what)?;
        Ok(Arg { v: p as u64, n: n as u64 })
    }
    pub fn lendable(k: Kind, only: Option<usize>) -> String {
        format!("{}{}, because this may change", array_name(k).unwrap_or_default(), only.map_or(String::new(), |n| format!(" with {n} elements")))
    }

    /// Is this an object that may have columns in it?
    pub fn is_columns(&self, v: Value) -> bool {
        matches!(kind_of(self.vm, v), Some((k, _)) if !matches!(k, CellKind::Closure | CellKind::NativeFn | CellKind::Proxy | CellKind::Array | CellKind::TypedArray))
    }
    /// Columns with one that `quick` does not lend. The values in `copied` are the arrays that get their elements back, and what they are here.
    pub fn columns(&mut self, v: Value, r: &'static Record, change: bool, copy: bool, table: &mut Vec<u64>, copied: &mut Vec<(Value, Kind, Arg)>) -> Result<Arg, No> {
        let mut n = 0;
        table.clear();
        for (i, f) in r.fields.iter().enumerate() {
            let mut one = |me: &mut Self| {
                let x = me.get(v, f.name)?;
                let what = array_name(f.kind).unwrap_or_default();
                let a = match crate::quick::lent(me.vm, x, f.kind, change).filter(|_| !copy) {
                    Some(a) => a,
                    None if change => {
                        let a = me.lend(x, f.kind, None, &what)?;
                        copied.push((x, f.kind, a));
                        a
                    }
                    None => me.elements(x, f.kind, None, &what).map(|(p, n)| Arg { v: p as u64, n: n as u64 })?,
                };
                if i == 0 {
                    n = a.n;
                } else if a.n != n {
                    return Err(No::new(format!("expected {n} elements, as in {}, found {}", r.names[0], a.n)));
                }
                table.push(a.v);
                Ok(())
            };
            one(self).map_err(|e: No| e.at(f.name).at("."))?;
        }
        Ok(Arg { v: table.as_ptr() as u64, n })
    }

    /// Which bytes this value is, for each typed array in it: what it is called, its buffer, and from where to where.
    pub fn spots(&self, v: Value, name: &str, edit: bool, all: &mut Vec<Spot>) -> Result<(), No> {
        let mut one = |v: Value, name: String| -> Result<(), No> {
            let Some((CellKind::TypedArray, p)) = kind_of(self.vm, v) else { return Ok(()) };
            let ta = unsafe { &*(self.vm.heap.ptr_to_raw(p) as *const TypedArrayCell) };
            let from = ta.byte_offset as usize;
            let x = Spot { name, edit, buffer: ta.ept_handle, from, to: from + ibex_vm::typed_array::typed_array_effective_byte_len(self.vm, ta) };
            if let Some(y) = all.iter().find(|y| (edit || y.edit) && x.buffer == y.buffer && x.from < y.to && y.from < x.to) {
                return Err(No { whole: true, ..No::new(format!("{} is the same memory as {}, and one of them may change", x.name, y.name)) });
            }
            all.push(x);
            Ok(())
        };
        if !self.is_columns(v) {
            return one(v, name.into());
        }
        let Some((CellKind::Object, p)) = kind_of(self.vm, v) else { return Ok(()) };
        let shape = unsafe { *(self.vm.heap.ptr_to_raw(p) as *const CellHeader) }.extra;
        for (atom, d) in self.vm.shapes.own_keys_in_order(shape) {
            if d.attrs & PROP_ACCESSOR == 0 && (atom as usize) < self.vm.roots.atoms.cells.len() {
                one(read_own_slot(self.vm, p, d.slot), format!("{name}.{}", self.vm.roots.atoms.get_str(atom)))?;
            }
        }
        Ok(())
    }
}

pub struct Spot {
    name: String,
    edit: bool,
    buffer: u32,
    from: usize,
    to: usize,
}

fn typed_kind(vm: &Vm, p: HeapPtr32) -> Option<TypedArrayKind> {
    let head = unsafe { *(vm.heap.ptr_to_raw(p) as *const CellHeader) };
    (head.kind() == Some(CellKind::TypedArray)).then(|| ibex_vm::typed_array::typed_array_kind_from_u16(head.aux())).flatten()
}
fn shared(vm: &Vm, ta: &TypedArrayCell) -> bool {
    !ta.buffer.is_null() && unsafe { *(vm.heap.ptr_to_raw(ta.buffer) as *const CellHeader) }.flags() & FLAG_AB_SHARED != 0
}

fn copy(vm: &Vm, ta: &TypedArrayCell, out: *mut u8, bytes: usize) -> Option<()> {
    let from = ta.byte_offset as usize;
    if bytes == 0 {
        return Some(());
    }
    #[cfg(feature = "shared")]
    if let Some((base, all)) = vm.heap.ept.resolve_buffer_shared(ta.ept_handle) {
        return (from + bytes <= all).then(|| unsafe { ibex_heap::shared_mem::raw_copy_from_shared(base.add(from), out, bytes) });
    }
    let ab = unsafe { &*(vm.heap.ptr_to_raw(ta.buffer) as *const ArrayBufferCell) };
    let (base, all) = vm.heap.ept.resolve_buffer_ro(if ta.buffer.is_null() { ta.ept_handle } else { ab.ept_handle })?;
    (from + bytes <= all).then(|| unsafe { out.copy_from_nonoverlapping(base.add(from), bytes) })
}

/// What was copied for a change goes back, if the array is still as long as it was.
pub fn back(vm: &Vm, v: Value, k: Kind, a: Arg) -> Result<(), &'static str> {
    const LOST: &str = "an array that was lent for a change has lost its memory, or has another length now";
    let Some((CellKind::TypedArray, p)) = kind_of(vm, v) else { return Err(LOST) };
    let ta = unsafe { &*(vm.heap.ptr_to_raw(p) as *const TypedArrayCell) };
    let (bytes, from) = (a.n as usize * k.size(), ta.byte_offset as usize);
    if ibex_vm::typed_array::is_typed_array_detached(vm, ta) || ibex_vm::typed_array::typed_array_effective_byte_len(vm, ta) != bytes {
        return Err(LOST);
    }
    if bytes == 0 {
        return Ok(());
    }
    match vm.heap.ept.resolve_buffer_rw(ta.ept_handle) {
        Some((base, all)) if from + bytes <= all => {
            unsafe { base.add(from).copy_from_nonoverlapping(a.v as *const u8, bytes) };
            Ok(())
        }
        _ => Err(LOST),
    }
}

fn bools(vm: &Vm, at: *const u8, n: usize) -> Result<(), No> {
    match unsafe { std::slice::from_raw_parts(at, n) }.iter().position(|x| *x > 1) {
        Some(i) => no(vm, Value::from_f64(unsafe { *at.add(i) } as f64), "0 or 1").map_err(|e: No| e.at(format!("[{i}]"))),
        None => Ok(()),
    }
}

/// Columns as records side by side, for a function that needs them so, and the other way round.
pub fn flat(r: &Record, table: &[u64], n: usize, out: *mut u8) {
    unsafe { out.write_bytes(0, n * r.size) };
    each(r, table, n, |field, column, size| unsafe { out.add(field).copy_from_nonoverlapping(column, size) });
}
pub fn unflat(r: &Record, table: &[u64], n: usize, from: *const u8) {
    each(r, table, n, |field, column, size| unsafe { column.copy_from_nonoverlapping(from.add(field), size) });
}
fn each(r: &Record, table: &[u64], n: usize, job: impl Fn(usize, *mut u8, usize)) {
    for (f, column) in r.fields.iter().zip(table) {
        let size = f.kind.size();
        (0..n).for_each(|i| job(i * r.size + f.at, unsafe { (*column as *mut u8).add(i * size) }, size));
    }
}

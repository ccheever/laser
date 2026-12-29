//! The quick pass: it looks at what JavaScript handed over, and lends or copies it if all of it is what the types say. It runs no JavaScript,
//! allocates nothing in the heap and changes nothing there, so it can give up at any point and nobody will know. It only takes names and
//! types, and knows nothing about Laser.
//!
//! What it takes is a part of what `read` takes, and the values are the same. The tests hold the two against each other.
use crate::{Arg, Kind, Pad, Record};
use ibex_heap::{ArrayCell, BoxedDoubleCell, CellHeader, CellKind, DoubleArrayCell, ElementsKind, FLAG_AB_RESIZABLE, FLAG_AB_SHARED, ObjectCell, SmallValueArrayCell, TypedArrayCell, TypedArrayKind};
use ibex_value::{HeapPtr32, SmallValue, Value};
use ibex_vm::Vm;
use ibex_vm::shape::PROP_ACCESSOR;

/// Records with more fields than this go the slow way.
pub const FIELDS: usize = 16;

// How a field of an object is written: the three lowest bits say what it is, and these are the values of the ones that matter here.
const SMALL: u32 = 4;                                       // a whole number of 29 bits, above these three
const NUMBER: u32 = 3;                                      // where a float lies
const NO: u32 = SmallValue::FALSE.0;
const YES: u32 = SmallValue::TRUE.0;
const AT_FLOAT: usize = std::mem::offset_of!(BoxedDoubleCell, value);
const SLOTS: usize = std::mem::size_of::<ObjectCell>();
const ELEMENTS: usize = std::mem::size_of::<SmallValueArrayCell>();

/// The library reads these forms itself where it reads in place. Does it mean the same ones?
pub fn knows(heap: &serde_json::Value) -> bool {
    let is = |name: &str, want: u32| heap[name].as_u64() == Some(want as u64);
    let small = |n: i32| SmallValue::from_smi(n).map(|v| v.0);
    is("small", SMALL) && is("yes", YES) && is("number", AT_FLOAT as u32) && small(5) == Some(5 << 3 | SMALL) && small(-5) == Some((-5i32 << 3) as u32 | SMALL)
        && SmallValue::from_boxed_double(HeapPtr32::new(64)).0 == 64 | NUMBER && SmallValue::from_object(HeapPtr32::new(64)).0 == 64 && YES - NO == 8
}

/// Where the fields of a record are in the objects of one shape.
#[derive(Clone, Default)]
pub struct Look {
    at: [u32; FIELDS],                                      // in bytes from where the object lies, in the order of the record
    head: u64,                                              // kind and shape of each object
    most: u32,                                              // the highest slot
}

/// A list of objects as it lies, for the library.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Laid {
    pub cage: *const u8,
    at: *const u32,
    len: u64,
    fields: *const u32,
}

impl Default for Laid {
    fn default() -> Self {
        Laid { cage: std::ptr::null(), at: std::ptr::NonNull::dangling().as_ptr(), len: 0, fields: std::ptr::null() }
    }
}

#[inline(always)]
unsafe fn word(p: *const u8) -> u32 {
    unsafe { (p as *const u32).read() }
}
#[inline(always)]
fn header(vm: &Vm, p: HeapPtr32) -> CellHeader {
    unsafe { *(vm.heap.ptr_to_raw(p) as *const CellHeader) }
}

/// Is this number one of these, exactly? `-0` is no whole number, because it would come back as `0`.
#[inline(always)]
pub fn fits(k: Kind, n: f64) -> bool {
    let whole = |back: f64| back == n && (n != 0.0 || n.is_sign_positive());
    match k {
        Kind::U8 => whole(n as u8 as f64),
        Kind::U16 => whole(n as u16 as f64),
        Kind::U32 => whole(n as u32 as f64),
        Kind::I8 => whole(n as i8 as f64),
        Kind::I16 => whole(n as i16 as f64),
        Kind::I32 => whole(n as i32 as f64),
        Kind::F32 | Kind::F64 => true,                      // an f32 is rounded, as a Float32Array does it
        _ => false,
    }
}

/// A test for one field that needs no jump: `(x - from) & mask` is 0 for the usual forms. What it refuses may still be right.
pub const fn usual(k: Kind) -> (u32, u32) {
    match k {
        Kind::U8 => (SMALL, !(0xff << 3)),
        Kind::U16 => (SMALL, !(0xffff << 3)),
        Kind::U32 => (SMALL, 1 << 31 | 7),
        Kind::I8 => ((-128i32 << 3) as u32 | SMALL, !(0xff << 3)),
        Kind::I16 => ((-32768i32 << 3) as u32 | SMALL, !(0xffff << 3)),
        Kind::I32 => (SMALL, 7),
        Kind::F32 | Kind::F64 => (NUMBER, 6),                           // small or a float
        Kind::Bool => (NO, !(YES - NO)),
        _ => (0, !0),
    }
}

/// The same question for any form.
unsafe fn right(cage: *const u8, x: u32, k: Kind) -> bool {
    match (k, x & 7) {
        (Kind::Bool, _) => x == NO || x == YES,
        (_, SMALL) => fits(k, (x as i32 >> 3) as f64),
        (_, NUMBER) => fits(k, unsafe { float(cage, x) }),
        _ => false,
    }
}
#[inline(always)]
unsafe fn float(cage: *const u8, x: u32) -> f64 {
    unsafe { (cage.add((x & !7) as usize + AT_FLOAT) as *const f64).read() }
}
/// Ibex has one NaN, so whoever reads through it never sees another one.
#[inline(always)]
fn plain(n: f64) -> f64 {
    if n.is_nan() { f64::NAN } else { n }
}

/// Are two names the same? Most are short, and those are compared here, because a call to `memcmp` takes longer than that.
#[inline(always)]
pub fn same(a: &str, b: &str) -> bool {
    let n = a.len();
    if n != b.len() {
        return false;
    }
    let (a, b) = (a.as_ptr(), b.as_ptr());
    // The first and the last bytes, which are the same ones in the middle.
    macro_rules! ends {
        ($t:ty) => {{
            let last = n - std::mem::size_of::<$t>();
            unsafe { (a as *const $t).read_unaligned() == (b as *const $t).read_unaligned() && (a.add(last) as *const $t).read_unaligned() == (b.add(last) as *const $t).read_unaligned() }
        }};
    }
    match n {
        0 => true,
        1 => unsafe { *a == *b },
        2..=3 => ends!(u16),
        4..=7 => ends!(u32),
        8..=16 => ends!(u64),
        _ => unsafe { std::slice::from_raw_parts(a, n) == std::slice::from_raw_parts(b, n) },
    }
}

impl Look {
    /// Find the fields of a record in a shape. False if one is missing, is worked out by a function, or is hidden from a loop.
    fn find(&mut self, vm: &Vm, shape: u32, r: &Record) -> bool {
        let (shapes, atoms, n) = (&vm.shapes, &vm.roots.atoms, r.names.len());
        if shapes.is_dict(shape) {
            return false;
        }
        self.most = 0;
        let (mut now, mut found, mut next) = (shape, 0u32, n);
        while now > 1 {                                     // the last field first, so `next` is usually the right one
            let s = shapes.get(now);
            now = s.parent;
            if s.key as usize >= atoms.cells.len() {
                continue;                                   // the empty shape, or a symbol, which no loop over names meets
            }
            let name = atoms.get_str(s.key);
            let open = s.attrs & PROP_ACCESSOR == 0;
            let which = if next > 0 && same(r.names[next - 1], name) { Some(next - 1) } else { r.names.iter().position(|x| same(x, name)) };
            if let Some(i) = which {
                if !open || found >> i & 1 == 1 {
                    return false;
                }
                (self.at[i], found, next) = ((SLOTS + 4 * s.slot as usize) as u32, found | 1 << i, i);
                self.most = self.most.max(s.slot);
            }                                               // nobody asked for the others
        }
        self.head = (shape as u64) << 32 | CellKind::Object as u64;
        found == (1u32 << n) - 1
    }
}

/// Look at every field of every object. `N` is how many fields there are, so that this has no loop inside. A field that is there only to make up
/// the number passes always.
unsafe fn all_right<const N: usize>(l: &Laid, look: &Look, r: &Record) -> bool {
    let (mut at, mut from, mut mask) = ([0u32; N], [0u32; N], [0u32; N]);
    for (i, f) in r.fields.iter().enumerate() {
        (at[i], (from[i], mask[i])) = (look.at[i], f.usual);
    }
    let (cage, list, wanted, most, len, mut i) = (l.cage, l.at, look.head, look.most, l.len as usize, 0);
    while i < len {
        let mut odd = 0;                                    // until there is an odd one, this goes on without a call, so all it needs stays in registers
        while i < len && odd == 0 {
            unsafe {
                let v = list.add(i).read();
                if v & 7 != 0 {
                    return false;                           // no object, and perhaps nothing that lies anywhere
                }
                let o = cage.add(v as usize);
                let head = (o as *const u64).read();
                if head & 0xffff_ffff_0000_00ff != wanted || head as u32 >> 16 <= most {
                    return false;                           // another shape, or some fields are not in the object itself
                }
                for k in 0..N {
                    odd |= word(o.add(at[k] as usize)).wrapping_sub(from[k]) & mask[k];
                }
            }
            i += 1;
        }
        if odd != 0 && !unsafe { looked_at_again(l, look, r, i - 1) } {
            return false;
        }
    }
    true
}

/// An object with a field that is not written in the usual way, but may be right.
#[inline(never)]
unsafe fn looked_at_again(l: &Laid, look: &Look, r: &Record, i: usize) -> bool {
    unsafe {
        let o = l.cage.add(l.at.add(i).read() as usize);
        r.fields.iter().zip(&look.at).all(|(f, at)| right(l.cage, word(o.add(*at as usize)), f.kind))
    }
}

/// A list of records that can be read as it lies. Each field of each object has been looked at then.
pub fn lay(vm: &Vm, v: Value, k: Kind, look: &mut Look, laid: &mut Laid) -> bool {
    let Kind::List(Kind::Record(r)) = k else { return false };
    let Some((list, p)) = array(vm, v).filter(|_| r.plain) else { return false };
    let cage = vm.heap.cage_base() as *const u8;
    laid.cage = cage;
    laid.len = list.header.extra as u64;
    laid.fields = look.at.as_ptr();
    if laid.len == 0 {
        return true;
    }
    if !values(vm, list, p) {
        return false;
    }
    unsafe {
        laid.at = cage.add(list.storage.raw() as usize + ELEMENTS) as *const u32;
        let first = laid.at.read();
        if first & 7 != 0 {
            return false;
        }
        let head = header(vm, HeapPtr32::new(first));
        head.kind() == Some(CellKind::Object) && look.find(vm, head.extra, r) && objects_right(laid, look, r)
    }
}

unsafe fn objects_right(laid: &Laid, look: &Look, r: &Record) -> bool {
    unsafe {
        match r.fields.len() {
            1 => all_right::<1>(laid, look, r),
            2 => all_right::<2>(laid, look, r),
            3 => all_right::<3>(laid, look, r),
            4 => all_right::<4>(laid, look, r),
            5 => all_right::<5>(laid, look, r),
            6 => all_right::<6>(laid, look, r),
            7..=8 => all_right::<8>(laid, look, r),
            9..=12 => all_right::<12>(laid, look, r),
            _ => all_right::<FIELDS>(laid, look, r),
        }
    }
}

fn cell(vm: &Vm, v: Value, kind: CellKind) -> Option<HeapPtr32> {
    let p = v.as_ptr().filter(|p| v.is_object() && !p.is_null())?;
    (header(vm, p).kind() == Some(kind)).then_some(p)
}
fn array(vm: &Vm, v: Value) -> Option<(&ArrayCell, HeapPtr32)> {
    let p = cell(vm, v, CellKind::Array)?;
    Some((unsafe { &*(vm.heap.ptr_to_raw(p) as *const ArrayCell) }, p))
}
pub fn is_array(vm: &Vm, v: Value) -> bool {
    cell(vm, v, CellKind::Array).is_some()
}
/// Are its elements side by side, four bytes each? A hole is among them as a word of its own, and no type takes that.
fn values(vm: &Vm, list: &ArrayCell, _at: HeapPtr32) -> bool {
    let kind = list.header.aux();
    if kind != ElementsKind::PackedValues as u16 && kind != ElementsKind::HoleyValues as u16 || list.storage.is_null() {
        return false;
    }
    let st = unsafe { &*(vm.heap.ptr_to_raw(list.storage) as *const SmallValueArrayCell) };
    st.header.kind() == Some(CellKind::SmallValueArray) && st.len >= list.header.extra
}

/// An argument that is not read in place.
pub fn take(vm: &Vm, v: Value, k: Kind, look: &mut Look, laid: &mut Laid, pad: &mut Pad) -> Option<Arg> {
    match k {
        Kind::List(inner @ Kind::Record(_)) => lay(vm, v, Kind::List(inner), look, laid).then(|| write(k, laid, pad)),
        Kind::List(inner) => numbers(vm, v, *inner, pad),
        Kind::Record(r) => record(vm, v, r, look, laid, pad),
        Kind::Bool => v.as_bool().map(|b| Arg { v: b as u64, n: 0 }),
        Kind::Text => v.is_string().then(|| numbers(vm, v, Kind::U8, pad)).flatten(),
        Kind::U64 | Kind::I64 | Kind::Sum(_) | Kind::Array(..) | Kind::Held(_) => None,
        _ => v.as_f64().filter(|n| fits(k, *n)).map(|n| Arg { v: bits(k, n), n: 0 }),
    }
}

/// A number that fits, as the word that the library takes.
pub fn bits(k: Kind, n: f64) -> u64 {
    match k {
        Kind::F32 | Kind::F64 => plain(n).to_bits(),
        _ => n as i64 as u64,
    }
}

fn record(vm: &Vm, v: Value, r: &'static Record, look: &mut Look, laid: &mut Laid, pad: &mut Pad) -> Option<Arg> {
    let p = cell(vm, v, CellKind::Object).filter(|_| r.plain)?;
    let one = p.raw();
    *laid = Laid { cage: vm.heap.cage_base() as *const u8, at: &one, len: 1, fields: look.at.as_ptr() };
    let fine = look.find(vm, header(vm, p).extra, r) && unsafe { objects_right(laid, look, r) };
    let arg = fine.then(|| Arg { v: unsafe { flat(r, laid, pad) } as u64, n: 0 });
    laid.at = std::ptr::NonNull::dangling().as_ptr();
    arg
}

/// Write out what `lay` has looked at.
pub fn write(k: Kind, laid: &Laid, pad: &mut Pad) -> Arg {
    let Kind::List(Kind::Record(r)) = k else { unreachable!("only lists of records are laid") };
    Arg { v: unsafe { flat(r, laid, pad) } as u64, n: laid.len }
}

/// The objects as records side by side, one field after the other, and not more objects at a time than stay near the processor.
unsafe fn flat(r: &Record, laid: &Laid, pad: &mut Pad) -> *const u8 {
    let n = laid.len as usize;
    let out = pad.room(n * r.size);
    if r.gaps {
        unsafe { out.write_bytes(0, n * r.size) };
    }
    for from in (0..n).step_by(128) {
        for (i, f) in r.fields.iter().enumerate() {
            let part = Column { laid, off: unsafe { *laid.fields.add(i) } as usize, from, to: n.min(from + 128), out: unsafe { out.add(f.at) }, step: r.size };
            unsafe { column(&part, f.kind) };
        }
    }
    out
}

struct Column<'a> {
    laid: &'a Laid,
    off: usize,
    from: usize,
    to: usize,
    out: *mut u8,
    step: usize,
}

impl Column<'_> {
    #[inline(always)]
    unsafe fn each<T>(&self, make: impl Fn(u32) -> T) {
        for i in self.from..self.to {
            unsafe {
                let o = self.laid.cage.add(self.laid.at.add(i).read() as usize);
                (self.out.add(i * self.step) as *mut T).write_unaligned(make(word(o.add(self.off))));
            }
        }
    }
}

unsafe fn column(c: &Column, k: Kind) {
    let cage = c.laid.cage;
    let whole = |x: u32| if x & 7 == SMALL { x as i32 >> 3 } else { unsafe { float(cage, x) as i64 as i32 } };
    let real = |x: u32| if x & 7 == SMALL { (x as i32 >> 3) as f64 } else { plain(unsafe { float(cage, x) }) };
    unsafe {
        match k {
            Kind::U8 | Kind::I8 => c.each(|x| whole(x) as u8),
            Kind::U16 | Kind::I16 => c.each(|x| whole(x) as u16),
            Kind::U32 | Kind::I32 => c.each(whole),
            Kind::F32 => c.each(|x| real(x) as f32),
            Kind::F64 => c.each(real),
            Kind::Bool => c.each(|x| x == YES),
            _ => unreachable!("such a record is not plain"),
        }
    }
}

/// The kind of typed array that has just these elements.
pub fn typed(k: Kind) -> Option<TypedArrayKind> {
    Some(match k {
        Kind::U8 => TypedArrayKind::Uint8,
        Kind::U16 => TypedArrayKind::Uint16,
        Kind::U32 => TypedArrayKind::Uint32,
        Kind::U64 => TypedArrayKind::BigUint64,
        Kind::I8 => TypedArrayKind::Int8,
        Kind::I16 => TypedArrayKind::Int16,
        Kind::I32 => TypedArrayKind::Int32,
        Kind::I64 => TypedArrayKind::BigInt64,
        Kind::F32 => TypedArrayKind::Float32,
        Kind::F64 => TypedArrayKind::Float64,
        _ => return None,
    })
}

/// The bytes of a typed array of the right kind, if nobody else can change or shrink them while the call runs. With `change`, only if we may.
pub fn lent(vm: &Vm, v: Value, k: Kind, change: bool) -> Option<Arg> {
    let p = cell(vm, v, CellKind::TypedArray)?;
    let ta = unsafe { &*(vm.heap.ptr_to_raw(p) as *const TypedArrayCell) };
    let want = if k == Kind::Bool { TypedArrayKind::Uint8 } else { typed(k)? };
    if ta.header.aux() != want as u16 || ibex_vm::typed_array::is_typed_array_detached(vm, ta) {
        return None;
    }
    if !ta.buffer.is_null() && header(vm, ta.buffer).flags() & (FLAG_AB_RESIZABLE | FLAG_AB_SHARED) != 0 {
        return None;
    }
    let (n, len) = (ta.header.extra as usize, ta.byte_len as usize);
    let (base, all) = if change { vm.heap.ept.resolve_buffer_rw(ta.ept_handle).map(|(p, n)| (p as *const u8, n)) } else { vm.heap.ept.resolve_buffer_ro(ta.ept_handle) }?;
    let from = ta.byte_offset as usize;
    if len != n * k.size() || from.checked_add(len)? > all {
        return None;
    }
    let at = unsafe { base.add(from) };
    if k == Kind::Bool && unsafe { std::slice::from_raw_parts(at, n) }.iter().fold(0, |all, x| all | x) > 1 {
        return None;
    }
    Some(Arg { v: at as u64, n: n as u64 })
}

/// Columns as the library takes them: where each begins. `None` if anything about them is not simple.
pub fn columns(vm: &Vm, v: Value, r: &Record, change: bool, look: &mut Look, table: &mut Vec<u64>) -> Option<Arg> {
    let p = cell(vm, v, CellKind::Object).filter(|_| r.names.len() <= FIELDS)?;
    if !look.find(vm, header(vm, p).extra, r) || header(vm, p).aux() as u32 <= look.most {
        return None;
    }
    let (o, mut n) = (vm.heap.ptr_to_raw(p) as *const u8, 0);
    table.clear();
    for (i, f) in r.fields.iter().enumerate() {
        let x = SmallValue(unsafe { word(o.add(look.at[i] as usize)) });
        let a = lent(vm, vm.unpack_small_value(x), f.kind, change)?;
        if i > 0 && a.n != n {
            return None;
        }
        n = a.n;
        table.push(a.v);
    }
    Some(Arg { v: table.as_ptr() as u64, n })
}

fn numbers(vm: &Vm, v: Value, k: Kind, pad: &mut Pad) -> Option<Arg> {
    if v.is_string() {
        let text = ibex_seam::as_ascii_str(vm, v).filter(|_| k == Kind::U8)?;
        return Some(Arg { v: text.as_ptr() as u64, n: text.len() as u64 });
    }
    let Some((list, p)) = array(vm, v) else { return lent(vm, v, k, false) };
    let n = list.header.extra as usize;
    if n == 0 {
        return Some(Arg { v: pad.room(0) as u64, n: 0 });
    }
    let (cage, st) = (vm.heap.cage_base() as *const u8, list.storage.raw() as usize);
    if list.header.aux() == ElementsKind::PackedDouble as u16 {
        let head = unsafe { &*(cage.add(st) as *const DoubleArrayCell) };
        if list.storage.is_null() || head.header.kind() != Some(CellKind::DoubleArray) || (head.len as usize) < n || k == Kind::Bool {
            return None;
        }
        let from = unsafe { std::slice::from_raw_parts(cage.add(st + std::mem::size_of::<DoubleArrayCell>()) as *const f64, n) };
        return floats(from, k, pad);
    }
    if !values(vm, list, p) || matches!(k, Kind::U64 | Kind::I64) {
        return None;
    }
    let from = unsafe { std::slice::from_raw_parts(cage.add(st + ELEMENTS) as *const u32, n) };
    let (low, mask) = usual(k);
    for x in from {
        if x.wrapping_sub(low) & mask != 0 && !unsafe { right(cage, *x, k) } {
            return None;
        }
    }
    let real = |x: u32| if x & 7 == SMALL { (x as i32 >> 3) as f64 } else { plain(unsafe { float(cage, x) }) };
    let whole = |x: u32| if x & 7 == SMALL { x as i32 >> 3 } else { unsafe { float(cage, x) as i64 as i32 } };
    Some(match k {
        Kind::U8 | Kind::I8 => copied(from, pad, |x| whole(x) as u8),
        Kind::U16 | Kind::I16 => copied(from, pad, |x| whole(x) as u16),
        Kind::U32 | Kind::I32 => copied(from, pad, whole),
        Kind::F32 => copied(from, pad, |x| real(x) as f32),
        Kind::F64 => copied(from, pad, real),
        _ => copied(from, pad, |x| x == YES),
    })
}

/// Floats side by side are what a `f64[]` is, so those are lent.
fn floats(from: &[f64], k: Kind, pad: &mut Pad) -> Option<Arg> {
    if k == Kind::F64 {
        let odd = from.iter().fold(false, |odd, n| odd | n.is_nan());
        return Some(if odd { copied(from, pad, plain) } else { Arg { v: from.as_ptr() as u64, n: from.len() as u64 } });
    }
    if !from.iter().all(|n| fits(k, *n)) {
        return None;
    }
    Some(match k {
        Kind::U8 | Kind::I8 => copied(from, pad, |n| n as i64 as u8),
        Kind::U16 | Kind::I16 => copied(from, pad, |n| n as i64 as u16),
        Kind::U32 | Kind::I32 => copied(from, pad, |n| n as i64 as u32),
        Kind::F32 => copied(from, pad, |n| plain(n) as f32),
        _ => return None,
    })
}

fn copied<A: Copy, T>(from: &[A], pad: &mut Pad, make: impl Fn(A) -> T) -> Arg {
    let out = pad.room(std::mem::size_of_val(from).max(from.len() * std::mem::size_of::<T>())) as *mut T;
    for (i, x) in from.iter().enumerate() {
        unsafe { out.add(i).write(make(*x)) };
    }
    Arg { v: out as u64, n: from.len() as u64 }
}

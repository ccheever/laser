// Typed FFI marshalling only. These offsets are the layout in records.lsrk.
// Preserve every float bit and every tag, even on invalid input.
use crate::*;
// Fixed stack prefix with an unbounded spill path. Short projection input
// can pass just the length of a component too large for any key.
#[derive(Clone)]
pub(crate) struct Inline<T, const N: usize> {
    small: [T; N],
    len: usize,
    spill: Vec<T>,
    lengths: bool,
}
pub(crate) type Words = Inline<u64, 1024>;
pub(crate) type Spec = Inline<u32, 256>;
impl<T: Copy + Default, const N: usize> Inline<T, N> {
    pub fn new(len: usize) -> Self {
        let mut v = Self {
            small: [T::default(); N],
            len: 0,
            spill: Vec::new(),
            lengths: false,
        };
        v.resize(len, T::default());
        v
    }
    pub fn resize(&mut self, n: usize, value: T) {
        u32::try_from(n).expect("scratch capacity exceeds the K ABI");
        if n > N || !self.spill.is_empty() {
            if self.spill.is_empty() {
                self.spill.reserve(n);
                self.spill.extend_from_slice(&self.small[..self.len]);
            }
            self.spill.resize(n, value);
        } else if n > self.len {
            self.small[self.len..n].fill(value);
        }
        self.len = n;
    }
    pub fn extend_from_slice(&mut self, x: &[T]) {
        let old = self.len;
        self.resize(
            old.checked_add(x.len()).expect("scratch length"),
            T::default(),
        );
        self[old..].copy_from_slice(x)
    }
    pub fn push(&mut self, v: T) {
        self.resize(self.len + 1, v);
    }
    pub fn extend(&mut self, x: impl IntoIterator<Item = T>) {
        for v in x {
            self.push(v);
        }
    }
}
impl Words {
    pub fn short() -> Self {
        let mut h = Self::new(8);
        h.lengths = true;
        h
    }
}
impl<T, const N: usize> std::ops::Deref for Inline<T, N> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        if self.spill.is_empty() {
            &self.small[..self.len]
        } else {
            &self.spill
        }
    }
}
impl<T, const N: usize> std::ops::DerefMut for Inline<T, N> {
    fn deref_mut(&mut self) -> &mut [T] {
        if self.spill.is_empty() {
            &mut self.small[..self.len]
        } else {
            &mut self.spill
        }
    }
}

pub(crate) trait Raw: Sized {
    fn lower(&self, words: &mut Words) -> u64;
    fn unpack(input: Option<&[u8]>, words: &[u64], word: u64) -> Self;
    fn lift(words: &[u64], word: u64) -> Self {
        Self::unpack(None, words, word)
    }
}
pub(crate) fn push(h: &mut Words, data: &[u64]) -> u64 {
    let at = h.len();
    h.extend_from_slice(data);
    at as u64
}
macro_rules! integer {
    ($($t:ty),+) => {$(
        impl Raw for $t {
            fn lower(&self,_:&mut Words)->u64 { *self as u64 }
            fn unpack(_:Option<&[u8]>,_:&[u64],v:u64)->Self { v as Self }
        }
    )+}
}
integer!(u32, u64, i64);
impl Raw for bool {
    fn lower(&self, _: &mut Words) -> u64 {
        *self as u64
    }
    fn unpack(_: Option<&[u8]>, _: &[u64], v: u64) -> Self {
        v != 0
    }
}
impl Raw for f64 {
    fn lower(&self, _: &mut Words) -> u64 {
        self.to_bits()
    }
    fn unpack(_: Option<&[u8]>, _: &[u64], v: u64) -> Self {
        Self::from_bits(v)
    }
}
pub(crate) fn blob(h: &mut Words, bytes: &[u8]) -> u64 {
    let p = push(h, &[bytes.len() as u64]);
    if h.lengths && bytes.len() > exact_store_api::MAX_KEY_BYTES {
        return p;
    }
    h.extend(bytes.chunks(8).map(|part| {
        let mut buf = [0; 8];
        buf[..part.len()].copy_from_slice(part);
        u64::from_le_bytes(buf)
    }));
    p
}
impl Raw for Vec<u8> {
    fn lower(&self, h: &mut Words) -> u64 {
        blob(h, self)
    }
    fn unpack(input: Option<&[u8]>, h: &[u64], v: u64) -> Self {
        let p = v as usize;
        let n = h[p] as usize;
        if let Some(s) = input {
            let start = h[p + 1] as usize;
            return s[start..start + n].to_vec();
        }
        h[p + 1..p + 1 + n.div_ceil(8)]
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .take(n)
            .collect()
    }
}
impl Raw for String {
    fn lower(&self, h: &mut Words) -> u64 {
        blob(h, self.as_bytes())
    }
    fn unpack(input: Option<&[u8]>, h: &[u64], v: u64) -> Self {
        Self::from_utf8(Vec::unpack(input, h, v)).unwrap()
    }
}
impl<T: Raw> Raw for Vec<T> {
    fn lower(&self, h: &mut Words) -> u64 {
        list(h, self)
    }
    fn unpack(input: Option<&[u8]>, h: &[u64], v: u64) -> Self {
        let p = v as usize;
        h[p + 1..p + 1 + h[p] as usize]
            .iter()
            .map(|&x| T::unpack(input, h, x))
            .collect()
    }
}
pub(crate) fn list<T: Raw>(h: &mut Words, items: &[T]) -> u64 {
    let p = push(h, &[items.len() as u64]) as usize;
    h.resize(h.len() + items.len(), 0);
    for (i, x) in items.iter().enumerate() {
        h[p + 1 + i] = x.lower(h);
    }
    p as u64
}
impl<T: Raw> Raw for Option<T> {
    fn lower(&self, h: &mut Words) -> u64 {
        let v = self.as_ref().map_or(0, |x| x.lower(h));
        push(h, &[self.is_some() as u64, v])
    }
    fn unpack(input: Option<&[u8]>, h: &[u64], v: u64) -> Self {
        (h[v as usize] != 0).then(|| T::unpack(input, h, h[v as usize + 1]))
    }
}
macro_rules! product {
    ($name:ident { $($field:ident),* }) => {
        impl Raw for $name {
            fn lower(&self,h:&mut Words)->u64 {
                let parts=[$(self.$field.lower(h)),*];
                push(h,&parts)
            }
            fn unpack(input:Option<&[u8]>,h:&[u64],v:u64)->Self {
                let mut fields=h[v as usize..].iter();
                Self{$($field:Raw::unpack(input,h,*fields.next().unwrap())),*}
            }
        }
    }
}
macro_rules! sum {
    ($name:ident { $($tag:literal $variant:ident $(($ty:ident))?),* }) => {
        impl Raw for $name {
            fn lower(&self,h:&mut Words)->u64 {
                let pair=match self {
                    $(sum!(@pattern x $variant $($ty)?)=>[$tag,sum!(@value x h $($ty)?)],)*
                };
                push(h,&pair)
            }
            fn unpack(input:Option<&[u8]>,h:&[u64],v:u64)->Self {
                match h[v as usize] {
                    $($tag=>Self::$variant $( (<$ty>::unpack(input,h,h[v as usize+1])) )?,)*
                    _=>unreachable!()
                }
            }
        }
    };
    (@pattern $x:ident $v:ident $t:ident)=>{Self::$v($x)};
    (@pattern $x:ident $v:ident)=>{Self::$v};
    (@value $x:ident $h:ident $t:ident)=>{$x.lower($h)};
    (@value $x:ident $h:ident)=>{0};
}
macro_rules! unit {
    ($name:ident { $($tag:literal $variant:ident),* }) => {
        impl Raw for $name {
            fn lower(&self,_:&mut Words)->u64 { match self {$(Self::$variant=>$tag,)*} }
            fn unpack(_:Option<&[u8]>,_:&[u64],v:u64)->Self { match v {$($tag=>Self::$variant,)*_=>unreachable!()} }
        }
    }
}
sum!(Value {0 Null,1 Unsigned(u64),2 Signed(i64),3 Number(f64),4 Boolean(bool),5 Text(String),6 Bytes(Bytes)});
product!(Row {
    shape,
    version,
    fields
});
product!(Delta { collection, edit });
sum!(DeltaEdit {0 Put(Row),1 Remove(Key),2 Replace(Page),3 Mark(Mark)});
unit!(Durability {0 Strict, 1 Relaxed});
sum!(SourceState {0 Keep, 1 Advance(Advance)});
product!(Advance { expected, next });
product!(Resume {
    head,
    tokens,
    durable
});
product!(Batch {
    source,
    seq,
    state,
    durability,
    deltas
});
product!(Page {
    ticket,
    served_position,
    rows
});
product!(Mark { span, coverage });
unit!(Coverage {0 Hole, 1 Loaded});
product!(Ticket {
    grant,
    source,
    collection,
    span,
    captured_seq,
    nonce
});
product!(Span { prefix, lo, hi });
sum!(Cut {0 Low, 1 Before(Position), 2 After(Position), 3 High});
product!(Position { order, key });
product!(Identity { collection, key });
product!(Located { identity, position });
sum!(Anchor {0 Start, 1 End, 2 At(Located)});
product!(Demand {
    collection,
    prefix,
    anchor,
    before,
    after,
    velocity_rows_per_second
});
product!(Counts {
    inserted,
    edited,
    moved,
    identical,
    absent,
    removed
});
product!(Ack {
    seq,
    durability,
    counts
});
sum!(ApplyReply {0 Accepted(Ack), 1 Repeated(u64), 2 Refused(Refusal)});
product!(Size { actual, limit });
product!(DemandSize {
    size,
    before,
    after
});
sum!(Refusal {0 Gap(u64), 1 WrongSource, 2 WrongCollection, 3 WrongShape, 4 WrongKey, 5 WrongNumber, 6 WrongSpan, 7 WrongPage, 8 StaleTicket, 9 StatePrecondition, 10 OversizeBatch(Size), 11 Aborted, 12 Unposted, 13 LostAuthority, 14 Full, 15 Busy, 16 IncompatibleStore, 17 DamagedStore, 18 Exhausted, 19 LostReply, 20 HostFailure, 21 SchemaChanged, 22 OversizeDemand(DemandSize), 23 LeaseExists, 26 GenerationExhausted, 27 TooManyTickets, 28 StrictRequired});
unit!(EdgeState {0 Loaded, 1 Filling, 2 Loading, 3 Hole, 4 End});
product!(Edge { state, cut });
product!(Presented { at, row });
product!(Insert { index, row });
product!(Delete { index, identity });
product!(Move { from, to, at });
product!(Update { index, row });
sum!(Edit {0 Insert(Insert), 1 Delete(Delete), 2 Move(Move), 3 Update(Update)});
sum!(Changes {0 Reset(Run), 1 Edit(Edits)});
product!(Receipt {
    grant,
    lease,
    generation,
    base,
    next,
    head,
    collection,
    prefix,
    anchor,
    low,
    high,
    changes
});

pub(crate) fn read_typed<T: Raw>(input: &mut &[u8], kind: u32) -> Result<T, Invalid> {
    let mut h = Words::new(256);
    loop {
        let v = ca_boundary::ffi::ca_wire_read(kind + 100, input, &mut h)
            .map_err(|_| Invalid::Length)?;
        if h[1] == 13 {
            h.resize(h.len() * 2, 0);
            continue;
        }
        let bytes = *input;
        *input = &input[h[2] as usize..];
        crate::status(h[1] as u32)?;
        return Ok(T::unpack(Some(bytes), &h, v));
    }
}
pub(crate) fn write_typed<T: Raw>(out: &mut Vec<u8>, value: &T, kind: u32) -> Result<(), Invalid> {
    let mut h = Words::new(8);
    let v = value.lower(&mut h);
    write_words(out, &h, v, kind)
}
pub(crate) fn write_words(out: &mut Vec<u8>, h: &[u64], v: u64, kind: u32) -> Result<(), Invalid> {
    let start = out.len();
    let mut room = 64;
    loop {
        out.resize(start + room, 0);
        let result = ca_boundary::ffi::ca_wire_write(kind, h, v, &mut out[start..]).unwrap();
        if result as u32 == 13 {
            room *= 2;
            continue;
        }
        out.truncate(start + (result >> 32) as usize);
        return crate::status(result as u32);
    }
}

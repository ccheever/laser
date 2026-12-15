// Typed FFI marshalling only. These offsets are the layout in records.lsrk.
// Preserve every float bit and every tag, even on invalid input.
use crate::*;
pub(crate) trait Raw: Sized {
    fn lower(&self, words: &mut Vec<u64>) -> u64;
    fn lift(words: &[u64], word: u64) -> Self;
}
pub(crate) fn push(h: &mut Vec<u64>, data: &[u64]) -> u64 {
    let at = h.len();
    h.extend_from_slice(data);
    at as u64
}
macro_rules! integer {
    ($($t:ty),+) => {$(
        impl Raw for $t {
            fn lower(&self,_:&mut Vec<u64>)->u64 { *self as u64 }
            fn lift(_:&[u64],v:u64)->Self { v as Self }
        }
    )+}
}
integer!(u32, u64, i64);
impl Raw for bool {
    fn lower(&self, _: &mut Vec<u64>) -> u64 {
        *self as u64
    }
    fn lift(_: &[u64], v: u64) -> Self {
        v != 0
    }
}
impl Raw for f64 {
    fn lower(&self, _: &mut Vec<u64>) -> u64 {
        self.to_bits()
    }
    fn lift(_: &[u64], v: u64) -> Self {
        Self::from_bits(v)
    }
}
pub(crate) fn blob(h: &mut Vec<u64>, bytes: &[u8]) -> u64 {
    let p = push(h, &[bytes.len() as u64]);
    h.extend(bytes.chunks(8).map(|part| {
        let mut buf = [0; 8];
        buf[..part.len()].copy_from_slice(part);
        u64::from_le_bytes(buf)
    }));
    p
}
impl Raw for Vec<u8> {
    fn lower(&self, h: &mut Vec<u64>) -> u64 {
        blob(h, self)
    }
    fn lift(h: &[u64], v: u64) -> Self {
        let p = v as usize;
        let n = h[p] as usize;
        h[p + 1..p + 1 + n.div_ceil(8)]
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .take(n)
            .collect()
    }
}
impl Raw for String {
    fn lower(&self, h: &mut Vec<u64>) -> u64 {
        blob(h, self.as_bytes())
    }
    fn lift(h: &[u64], v: u64) -> Self {
        Self::from_utf8(Vec::lift(h, v)).unwrap()
    }
}
impl<T: Raw> Raw for Vec<T> {
    fn lower(&self, h: &mut Vec<u64>) -> u64 {
        list(h, self)
    }
    fn lift(h: &[u64], v: u64) -> Self {
        let p = v as usize;
        h[p + 1..p + 1 + h[p] as usize]
            .iter()
            .map(|&x| T::lift(h, x))
            .collect()
    }
}
pub(crate) fn list<T: Raw>(h: &mut Vec<u64>, items: &[T]) -> u64 {
    let p = push(h, &[items.len() as u64]) as usize;
    h.resize(h.len() + items.len(), 0);
    for (i, x) in items.iter().enumerate() {
        h[p + 1 + i] = x.lower(h);
    }
    p as u64
}
impl<T: Raw> Raw for Option<T> {
    fn lower(&self, h: &mut Vec<u64>) -> u64 {
        let v = self.as_ref().map_or(0, |x| x.lower(h));
        push(h, &[self.is_some() as u64, v])
    }
    fn lift(h: &[u64], v: u64) -> Self {
        (h[v as usize] != 0).then(|| T::lift(h, h[v as usize + 1]))
    }
}
macro_rules! product {
    ($name:ident { $($field:ident),* }) => {
        impl Raw for $name {
            fn lower(&self,h:&mut Vec<u64>)->u64 {
                let parts=[$(self.$field.lower(h)),*];
                push(h,&parts)
            }
            fn lift(h:&[u64],v:u64)->Self {
                let mut fields=h[v as usize..].iter();
                Self{$($field:Raw::lift(h,*fields.next().unwrap())),*}
            }
        }
    }
}
macro_rules! sum {
    ($name:ident { $($tag:literal $variant:ident $(($ty:ident))?),* }) => {
        impl Raw for $name {
            fn lower(&self,h:&mut Vec<u64>)->u64 {
                let pair=match self {
                    $(sum!(@pattern x $variant $($ty)?)=>[$tag,sum!(@value x h $($ty)?)],)*
                };
                push(h,&pair)
            }
            fn lift(h:&[u64],v:u64)->Self {
                match h[v as usize] {
                    $($tag=>Self::$variant $( (<$ty>::lift(h,h[v as usize+1])) )?,)*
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
            fn lower(&self,_:&mut Vec<u64>)->u64 { match self {$(Self::$variant=>$tag,)*} }
            fn lift(_:&[u64],v:u64)->Self { match v {$($tag=>Self::$variant,)*_=>unreachable!()} }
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
    let mut h = vec![0; 64];
    loop {
        let v = ca_boundary::ffi::ca_wire_read(kind, input, &mut h).unwrap();
        if h[1] == 13 {
            h.resize(h.len() * 2, 0);
            continue;
        }
        *input = &input[h[2] as usize..];
        crate::status(h[1] as u32)?;
        return Ok(T::lift(&h, v));
    }
}
pub(crate) fn write_typed<T: Raw>(out: &mut Vec<u8>, value: &T, kind: u32) -> Result<(), Invalid> {
    let mut h = vec![0; 8];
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

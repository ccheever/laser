// Positional foreign type projections. Only K sees the wire keys,
// optional-field policy, escape sequences and decimal spelling.
use super::{api, Abandoned, CapabilityInfo, Kind, Recovery};
use exact_session_host::StyleChange;
use exact_studio::api as st;

#[derive(Default)]
pub(super) struct Tape {
    pub words: Vec<u64>,
    pub text: Vec<u8>,
}
struct Cursor<'a> {
    words: &'a [u64],
    text: &'a [u8],
}
pub(super) trait Sink {
    fn word(&mut self, value: u64);
    fn bytes(&mut self, value: &[u8]);
}
impl Sink for Tape {
    fn word(&mut self, value: u64) {
        self.words.push(value);
    }
    fn bytes(&mut self, value: &[u8]) {
        self.text.extend_from_slice(value);
    }
}
#[derive(Default)]
struct Measure(u64, u64);
impl Sink for Measure {
    fn word(&mut self, _: u64) {
        self.0 += 1;
    }
    fn bytes(&mut self, value: &[u8]) {
        self.1 += value.len() as u64;
    }
}
trait Value: Sized {
    fn put(&self, t: &mut impl Sink);
    fn get(c: &mut Cursor<'_>) -> Self;
}
impl Value for u64 {
    fn put(&self, t: &mut impl Sink) {
        t.word(*self);
    }
    fn get(c: &mut Cursor<'_>) -> Self {
        let (x, rest) = c.words.split_first().unwrap();
        c.words = rest;
        *x
    }
}
impl Value for u16 {
    fn put(&self, t: &mut impl Sink) {
        u64::from(*self).put(t);
    }
    fn get(c: &mut Cursor<'_>) -> Self {
        u64::get(c).try_into().unwrap()
    }
}
impl Value for String {
    fn put(&self, t: &mut impl Sink) {
        (self.len() as u64).put(t);
        t.bytes(self.as_bytes());
    }
    fn get(c: &mut Cursor<'_>) -> Self {
        let len = u64::get(c) as usize;
        let (part, rest) = c.text.split_at(len);
        c.text = rest;
        String::from_utf8(part.into()).unwrap()
    }
}
impl<T: Value> Value for Vec<T> {
    fn put(&self, t: &mut impl Sink) {
        (self.len() as u64).put(t);
        for x in self {
            x.put(t);
        }
    }
    fn get(c: &mut Cursor<'_>) -> Self {
        (0..u64::get(c)).map(|_| T::get(c)).collect()
    }
}
impl<T: Value> Value for Option<T> {
    fn put(&self, t: &mut impl Sink) {
        u64::from(self.is_some()).put(t);
        if let Some(x) = self {
            x.put(t);
        }
    }
    fn get(c: &mut Cursor<'_>) -> Self {
        (u64::get(c) != 0).then(|| T::get(c))
    }
}

macro_rules! row {
    ($ty:ty, $($f:ident),+) => {
        impl Value for $ty {
            fn put(&self,t:&mut impl Sink) { $(self.$f.put(t);)+ }
            fn get(c:&mut Cursor<'_>) -> Self { Self { $($f: Value::get(c)),+ } }
        }
    }
}
macro_rules! choices {
    ($ty:ty, $($tag:literal $v:ident $( { $($f:ident),+ } )? $(($inner:ident))?),+) => {
        impl Value for $ty {
            fn put(&self,t:&mut impl Sink) {
                match self {
                    $(Self::$v $( { $($f),+ } )? $(($inner))? => {
                        t.word($tag);
                        $($($f.put(t);)+)?
                        $($inner.put(t);)?
                    }),+
                }
            }
            fn get(c:&mut Cursor<'_>) -> Self {
                match u64::get(c) {
                    $($tag => Self::$v $( { $($f: Value::get(c)),+ } )? $((choices!(@inner $inner c)))?),+,
                    _ => unreachable!("invalid variant from archive")
                }
            }
        }
    };
    (@inner $ignore:ident $c:ident) => { Value::get($c) }
}
row!(CapabilityInfo, ticket, session, generation, owner, kind);
choices!(Kind, 0 OneShot, 1 Subscription, 2 Durable(recovery));
choices!(Recovery, 0 Idempotent, 1 Unknown);
row!(api::Requested, ticket, issued, handler, from, settled);
row!(api::Cited, turn, checkpoint, input);
row!(api::Settled, how, by, because);
choices!(api::How, 0 Completed, 1 Cancelled, 2 RefusedAtDoor);
choices!(api::Handler, 0 Action{name,at}, 1 Lands{target,at}, 2 Router, 3 Absent);
choices!(api::Input, 0 Studio(op), 1 Scroll{target,offset}, 2 Clock{by_ms},
    3 Open{url}, 4 Press{target}, 5 Type{target,text}, 6 Back, 7 Deliver{ticket,reply},
    8 Edit{token}, 9 Style{target,property,value}, 10 Other{kind});
choices!(StyleChange, 0 Remove, 1 Set(value));
choices!(st::Op, 0 Declare(items), 1 Select(name), 2 Deselect(name), 3 Input{scenario,input},
    4 Edit{token,value}, 5 Tick{wait_ms}, 6 Read);
row!(
    st::Scenario,
    name,
    host,
    url,
    prefix,
    fixture,
    reads,
    cached
);
choices!(st::Input, 0 Press(id), 1 Type{test_id,text}, 2 Back);
row!(st::Answer, method, url, reply);
choices!(st::Reply, 0 Response{status,body}, 1 Failed(message));
choices!(st::Read, 0 Texts(id), 1 Style{test_id,property});
row!(st::Made, preview, design);
row!(st::Preview, url, seen);
choices!(st::Seen, 0 Texts{test_id,texts}, 1 Style{test_id,property,value});

impl Tape {
    pub fn measure(e: &Abandoned) -> (u64, u64) {
        let mut size = Measure::default();
        e.capability.put(&mut size);
        e.why.put(&mut size);
        (size.0 + 2, size.1)
    }
    pub fn header(e: &Abandoned, present: bool, seq: u64) -> Self {
        let mut t = Self::default();
        e.capability.put(&mut t);
        u64::from(present).put(&mut t);
        seq.put(&mut t);
        t
    }
    pub fn from_entry(e: &Abandoned, seq: u64) -> Self {
        let mut t = Self::default();
        Self::write_entry(e, seq, &mut t);
        t
    }
    pub fn write_entry(e: &Abandoned, seq: u64, t: &mut impl Sink) {
        e.capability.put(t);
        1u64.put(t);
        e.why.put(t);
        seq.put(t);
    }
    pub fn unpack(&self) -> (CapabilityInfo, Option<api::Requested>, u64) {
        let mut c = Cursor {
            words: &self.words,
            text: &self.text,
        };
        (Value::get(&mut c), Value::get(&mut c), Value::get(&mut c))
    }
}

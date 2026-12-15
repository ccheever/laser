// The Rust surface only projects typed fields to ordered slots. K owns
// wire names, variant representation, validation and JSON output.
include!(concat!(env!("K_ABI"), "/studio.rs"));
pub use exact_session_host::Applied;
use serde::{Deserialize, Serialize};
use serde_json::{value::RawValue, Value};
pub type Revision = String;
pub trait Studio {
    fn call(&mut self, op: Op) -> Result<Said, Refused>;
}

fn document(id: u32, mode: u32, bytes: &[u8]) -> Result<String, String> {
    let cap = u32::try_from(bytes.len()).map_err(|_| "input exceeds K slice limit")?;
    let mut dst = vec![0; cap.saturating_add(64) as usize];
    loop {
        let size = ffi::st_transform(id, mode, bytes, &mut dst).map_err(|e| format!("{e:?}"))?;
        match size {
            -1 if dst.len() < u32::MAX as usize => {
                dst.resize((dst.len() * 2).min(u32::MAX as usize), 0)
            }
            n if n < 0 => return Err(format!("invalid Studio value for type {id}")),
            n => {
                dst.truncate(usize::try_from(n).unwrap());
                return String::from_utf8(dst).map_err(|e| e.to_string());
            }
        }
    }
}

// K's events name every member and order every value. The serializer
// only lays the values out (compact, pretty, or as a Value).
fn events(json: &[u8]) -> Result<Vec<u8>, String> {
    let cap = u32::try_from(json.len()).map_err(|_| "input exceeds K slice limit")?;
    let mut dst = vec![0; (cap as usize).saturating_mul(2).saturating_add(64).min(u32::MAX as usize)];
    loop {
        match ffi::st_events(json, &mut dst).map_err(|e| format!("{e:?}"))? {
            -1 if dst.len() < u32::MAX as usize => dst.resize((dst.len() * 2).min(u32::MAX as usize), 0),
            n if n < 0 => return Err("invalid K serialization events".into()),
            n => {
                dst.truncate(n as usize);
                return Ok(dst);
            }
        }
    }
}
fn word(b: &[u8], at: usize) -> usize {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap()) as usize
}
// The bytes of one event and its children.
fn extent(b: &[u8]) -> usize {
    match b[0] {
        1 | 2 => 9 + word(b, 5),
        3 => 5 + word(b, 1),
        4 => 9,
        _ => 1,
    }
}
struct Event<'a>(&'a [u8]);
impl Serialize for Event<'_> {
    fn serialize<S: serde::Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        use serde::ser::{Error, SerializeMap, SerializeSeq};
        let b = self.0;
        match b[0] {
            1 | 2 => {
                let mut rest = &b[9..9 + word(b, 5)];
                let mut next = || {
                    let size = extent(rest);
                    let (head, tail) = rest.split_at(size);
                    rest = tail;
                    Event(head)
                };
                if b[0] == 1 {
                    let mut map = out.serialize_map(Some(word(b, 1)))?;
                    for _ in 0..word(b, 1) {
                        let key = next();
                        map.serialize_entry(&key, &next())?;
                    }
                    map.end()
                } else {
                    let mut seq = out.serialize_seq(Some(word(b, 1)))?;
                    for _ in 0..word(b, 1) {
                        seq.serialize_element(&next())?;
                    }
                    seq.end()
                }
            }
            3 => out.serialize_str(std::str::from_utf8(&b[5..5 + word(b, 1)]).map_err(S::Error::custom)?),
            4 => out.serialize_u64(u64::from_le_bytes(b[1..9].try_into().unwrap())),
            5 => out.serialize_bool(true),
            6 => out.serialize_bool(false),
            7 => out.serialize_unit(),
            _ => Err(S::Error::custom("unknown K serialization event")),
        }
    }
}

trait Slots: Sized {
    fn slots(&self) -> Value;
    fn lift(v: &Value) -> Option<Self>;
}
macro_rules! primitive {
    ($($t:ty),*) => {$(
        impl Slots for $t {
            fn slots(&self)->Value { Value::from(self.clone()) }
            fn lift(v:&Value)->Option<Self> { serde_json::from_value(v.clone()).ok() }
        }
    )*}
}
primitive!(String, u16, u64, usize, bool);
impl<T: Slots> Slots for Vec<T> {
    fn slots(&self) -> Value {
        Value::Array(self.iter().map(Slots::slots).collect())
    }
    fn lift(v: &Value) -> Option<Self> {
        v.as_array()?.iter().map(T::lift).collect()
    }
}
impl<T: Slots> Slots for Option<T> {
    fn slots(&self) -> Value {
        self.as_ref().map_or(Value::Null, Slots::slots)
    }
    fn lift(v: &Value) -> Option<Self> {
        if v.is_null() {
            Some(None)
        } else {
            Some(Some(T::lift(v)?))
        }
    }
}
impl<A: Slots, B: Slots> Slots for (A, B) {
    fn slots(&self) -> Value {
        Value::Array(vec![self.0.slots(), self.1.slots()])
    }
    fn lift(v: &Value) -> Option<Self> {
        Some((A::lift(v.get(0)?)?, B::lift(v.get(1)?)?))
    }
}
macro_rules! bridge {
    ($ty:ident,$id:literal) => {
        impl Serialize for $ty {
            fn serialize<S: serde::Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
                use serde::ser::Error;
                let bytes = serde_json::to_vec(&self.slots()).map_err(S::Error::custom)?;
                let text = document($id, 1, &bytes).map_err(S::Error::custom)?;
                let events = events(text.as_bytes()).map_err(S::Error::custom)?;
                Event(&events).serialize(out)
            }
        }
        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
                use serde::de::Error;
                let raw = Box::<RawValue>::deserialize(input)?;
                let text = document($id, 2, raw.get().as_bytes()).map_err(D::Error::custom)?;
                let slots = serde_json::from_str(&text).map_err(D::Error::custom)?;
                Self::lift(&slots).ok_or_else(|| D::Error::custom("invalid K field projection"))
            }
        }
    };
}
macro_rules! record {
    ($ty:ident,$id:literal,$($field:ident:$t:ty),+) => {
        #[derive(Clone,Debug,PartialEq,Eq)]
        pub struct $ty { $(pub $field:$t),+ }
        impl Slots for $ty {
            fn slots(&self)->Value { Value::Array(vec![$(self.$field.slots()),+]) }
            fn lift(v:&Value)->Option<Self> {
                let mut it=v.as_array()?.iter();
                Some(Self{$($field:Slots::lift(it.next()?)?),+})
            }
        }
        bridge!($ty,$id);
    }
}
record!(Scenario,10,name:String,host:String,url:String,prefix:Vec<Input>,fixture:Vec<Answer>,reads:Vec<Read>,cached:Option<Made>);
record!(Answer,11,method:String,url:String,reply:Reply);
record!(Preview,12,url:String,seen:Vec<Seen>);
record!(Made,13,preview:Preview,design:Revision);
record!(Bounds,14,live:usize,refreshes:usize);
impl Copy for Bounds {}
record!(Board,15,design:Revision,bounds:Bounds,cards:Vec<Card>);
record!(Card,16,name:String,host:String,live:bool,refreshing:bool,preview:Option<Made>,current:bool,refused:Option<String>);
record!(Refused,17,code:Code,message:String,fix:String);

macro_rules! variants {
    ($ty:ident,$id:literal;
        $($a:literal $simple:ident($arg:ty)),* ;
        $($b:literal $named:ident { $($field:ident:$t:ty),+ }),* ;
        $($c:literal $unit:ident),*) => {
        #[derive(Clone,Debug,PartialEq,Eq)]
        pub enum $ty { $($simple($arg),)* $($named{$($field:$t),+},)* $($unit,)* }
        impl Slots for $ty {
            fn slots(&self)->Value {
                Value::Array(match self {
                    $(Self::$simple(x)=>vec![Value::from($a),x.slots()],)*
                    $(Self::$named{$($field),+}=>vec![Value::from($b),Value::Array(vec![$($field.slots()),+])],)*
                    $(Self::$unit=>vec![Value::from($c)],)*
                })
            }
            fn lift(v:&Value)->Option<Self> {
                Some(match v.get(0)?.as_u64()? {
                    $($a=>Self::$simple(Slots::lift(v.get(1)?)?),)*
                    $($b=>{
                        let mut it=v.get(1)?.as_array()?.iter();
                        Self::$named{$($field:Slots::lift(it.next()?)?),+}
                    },)*
                    $($c=>Self::$unit,)*
                    _=>return None
                })
            }
        }
        bridge!($ty,$id);
    }
}
variants!(Input,30; 0 Press(String); 1 Type{test_id:String,text:String}; 2 Back);
variants!(Reply,31; 1 Failed(String); 0 Response{status:u16,body:String};);
variants!(Read,32; 0 Texts(String); 1 Style{test_id:String,property:String};);
variants!(Seen,33;; 0 Texts{test_id:String,texts:Vec<String>},1 Style{test_id:String,property:String,value:Option<String>};);
variants!(Op,34; 0 Declare(Vec<Scenario>),1 Select(String),2 Deselect(String);
    3 Input{scenario:String,input:Input},4 Edit{token:String,value:String},5 Tick{wait_ms:u64};6 Read);
variants!(Said,35; 0 Board(Board); 1 Edited{design:Revision,copies:Vec<(String,Applied)>},
    2 Ticked{started:Vec<String>,finished:Vec<String>,running:usize};);
variants!(Code,36;;; 0 Unknown,1 Declared,2 NoHost,3 LiveBound,4 NotReproduced,5 Edit);
impl Copy for Code {}
impl Slots for Applied {
    fn slots(&self) -> Value {
        let ordinal = match self {
            Self::Kept => 0,
            Self::Reopen => 1,
            Self::Replayed => 2,
        };
        Value::Array(vec![Value::from(ordinal)])
    }
    fn lift(v: &Value) -> Option<Self> {
        Some(match v.get(0)?.as_u64()? {
            0 => Self::Kept,
            1 => Self::Reopen,
            2 => Self::Replayed,
            _ => return None,
        })
    }
}
impl Refused {
    pub fn new(code: Code, message: impl Into<String>, fix: impl Into<String>) -> Self {
        let (m, f) = (message.into(), fix.into());
        let total = u32::try_from(m.len() + f.len()).expect("refusal exceeds K slice limit");
        let mut dst = vec![0; total.saturating_add(128) as usize];
        let code = code as u32;
        let n = loop {
            let n = ffi::st_new(code, m.as_bytes(), f.as_bytes(), &mut dst).unwrap();
            if n != -1 {
                break n;
            }
            assert!(
                dst.len() < u32::MAX as usize,
                "encoded refusal exceeds K slice limit"
            );
            dst.resize((dst.len() * 2).min(u32::MAX as usize), 0);
        };
        serde_json::from_slice(&dst[..usize::try_from(n).unwrap()]).unwrap()
    }
}

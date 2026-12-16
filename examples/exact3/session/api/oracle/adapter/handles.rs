// The Serde caller owns the visitor, typed payloads, and error type.
// Field order, lookup, duplicates and required slots are K decisions.
use crate::k::{LaserError, SaFields, sa_struct, sa_visit};
use crate::*;
use serde::de::{DeserializeSeed, Error, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::ser::SerializeStruct;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

type Visit = fn(u32, u32, &[u8], u64, &mut SaFields) -> Result<u32, LaserError>;
struct Key<'a>(u32, &'a mut SaFields, Visit);
impl<'de> DeserializeSeed<'de> for Key<'_> {
    type Value = u32;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<u32, D::Error> {
        d.deserialize_identifier(self)
    }
}
impl Visitor<'_> for Key<'_> {
    type Value = u32;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("field identifier")
    }
    fn visit_str<E: Error>(self, key: &str) -> Result<u32, E> {
        self.visit_bytes(key.as_bytes())
    }
    fn visit_bytes<E: Error>(self, key: &[u8]) -> Result<u32, E> {
        Ok((self.2)(self.0, 1, key, 0, self.1).unwrap())
    }
    fn visit_u64<E: Error>(self, index: u64) -> Result<u32, E> {
        Ok((self.2)(self.0, 2, &[], index, self.1).unwrap())
    }
}

macro_rules! transport {
    ($visit:ident, $tag:literal, $name:ident, $expected:literal, $($slot:literal $key:ident: $ty:ty => $extract:ident),+) => {
        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                let mut fields = SaFields { seen: 0 };
                let n = $visit($tag, 4, &[], 0, &mut fields).unwrap();
                let mut out = serializer.serialize_struct(stringify!($name), n as usize)?;
                loop {
                    match $visit($tag, 0, &[], 0, &mut fields).unwrap() {
                        0 => return out.end(),
                        $($slot => out.serialize_field(stringify!($key), &self.$key)?,)+
                        _ => unreachable!(),
                    }
                }
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                const NAMES: &[&str] = &[$(stringify!($key)),+];
                struct Record;
                impl<'de> Visitor<'de> for Record {
                    type Value = $name;
                    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                        f.write_str(concat!("struct ", stringify!($name)))
                    }
                    fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<$name, A::Error> {
                        let mut fields = SaFields { seen: 0 };
                        $(let mut $key: Option<$ty> = None;)+
                        loop {
                            let slot = $visit($tag, 0, &[], 0, &mut fields).unwrap();
                            let short = || A::Error::invalid_length(slot as usize - 1,
                                &$expected);
                            match slot {
                                0 => return Ok($name { $($key: $key.unwrap(),)+ }),
                                $($slot => $key = Some(a.next_element()?.ok_or_else(short)?),)+
                                _ => unreachable!(),
                            }
                        }
                    }
                    fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<$name, A::Error> {
                        let mut fields = SaFields { seen: 0 };
                        $(let mut $key: Option<$ty> = None;)+
                        while let Some(slot) = a.next_key_seed(Key($tag, &mut fields, $visit))? {
                            match slot {
                                0 => { a.next_value::<IgnoredAny>()?; }
                                $($slot => $key = Some(a.next_value()?),)+
                                _ => return Err(A::Error::duplicate_field(NAMES[slot as usize - 101])),
                            }
                        }
                        match $visit($tag, 3, &[], 0, &mut fields).unwrap() {
                            0 => Ok($name { $($key: $key.$extract(),)+ }),
                            slot => Err(A::Error::missing_field(NAMES[slot as usize - 1])),
                        }
                    }
                }
                d.deserialize_struct(stringify!($name), NAMES, Record)
            }
        }
    };
}

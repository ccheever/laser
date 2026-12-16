// Host for arbitrary caller-provided serde implementations. K issues the
// field requests and owns the cursor. These slots hold borrowed Rust values
// or in-progress outputs of the caller's generic deserializer.
use super::native::{AccountSchedule, HeadlessWakeBudget, WakeOutcome};
use super::{k, SyncRegistration, TaskConstraints};
use serde::de::{DeserializeSeed, Error, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::de::{EnumAccess, Unexpected, VariantAccess};
use serde::ser::{SerializeStruct, SerializeStructVariant};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

#[derive(Clone, Copy)]
struct Cursor<const ID: u32>(u32);
impl<const ID: u32> Cursor<ID> {
    fn request(self, event: u32, ordinal: u64, key: &[u8]) -> u32 {
        // Longer identifiers cannot equal any field in the K descriptors.
        k::bg_codec(ID, event, self.0, ordinal, super::window(key, 0, 64)).unwrap()
    }
    fn count(self) -> usize {
        self.request(0, 0, &[]).checked_sub(64).unwrap() as usize
    }
    fn next(&mut self) -> u32 {
        let reply = self.request(1, 0, &[]);
        self.0 = reply >> 8;
        reply & 255
    }
}
impl<'de, const ID: u32> DeserializeSeed<'de> for Cursor<ID> {
    type Value = u32;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<u32, D::Error> {
        d.deserialize_identifier(self)
    }
}
impl<'de, const ID: u32> Visitor<'de> for Cursor<ID> {
    type Value = u32;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(if ID == 5 {
            "variant identifier"
        } else {
            "field identifier"
        })
    }
    fn visit_bytes<E: Error>(self, key: &[u8]) -> Result<u32, E> {
        match self.request(2, 0, key) {
            10 => Err(E::unknown_variant(&String::from_utf8_lossy(key), VARIANTS)),
            reply => Ok(reply),
        }
    }
    fn visit_str<E: Error>(self, key: &str) -> Result<u32, E> {
        self.visit_bytes(key.as_bytes())
    }
    fn visit_u64<E: Error>(self, index: u64) -> Result<u32, E> {
        match self.request(3, index, &[]) {
            10 => Err(E::invalid_value(
                Unexpected::Unsigned(index),
                &"variant index 0 <= i < 3",
            )),
            reply => Ok(reply),
        }
    }
}

struct Read<const ID: u32>;
macro_rules! reader {
    ($id:literal, $out:ty, $($path:ident)::+, $expected:literal, $short:literal, $($i:literal => $field:ident),+) => {
        impl Read<$id> {
            const FIELDS: &'static [&'static str] = &[$(stringify!($field)),+];
        }
        impl<'de> Visitor<'de> for Read<$id> {
            type Value = $out;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str($expected)
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut input: A) -> Result<$out, A::Error> {
                let mut c = Cursor::<$id>(0);
                $(let mut $field = None;)+
                loop {
                    match c.next() {
                        $($i => $field = Some(input.next_element()?.ok_or_else(||
                            A::Error::invalid_length($i - 1, &$short))?),)+
                        8 => break,
                        _ => unreachable!(),
                    }
                }
                Ok($($path)::+ { $($field: $field.unwrap()),+ })
            }
            fn visit_map<A: MapAccess<'de>>(self, mut input: A) -> Result<$out, A::Error> {
                let mut c = Cursor::<$id>(0);
                $(let mut $field = None;)+
                while let Some(action) = input.next_key_seed(c)? {
                    match action & 255 {
                        $($i => {
                            $field = Some(input.next_value()?);
                            c.0 = action >> 8;
                        },)+
                        9 => { input.next_value::<IgnoredAny>()?; }
                        n @ 17..=19 => return Err(A::Error::duplicate_field(Self::FIELDS[(n-17) as usize])),
                        _ => unreachable!(),
                    }
                }
                match c.request(4, 0, &[]) {
                    8 => Ok($($path)::+ { $($field: $field.unwrap()),+ }),
                    n @ 33..=35 => Err(A::Error::missing_field(Self::FIELDS[(n-33) as usize])),
                    _ => unreachable!(),
                }
            }
        }
    };
}
macro_rules! record {
    ($id:literal, $ty:ident, $expected:literal, $short:literal, $($i:literal => $field:ident),+) => {
        reader!($id, $ty, $ty, $expected, $short, $($i => $field),+);
        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                d.deserialize_struct(stringify!($ty), Read::<$id>::FIELDS, Read::<$id>)
            }
        }
        impl Serialize for $ty {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                let mut c = Cursor::<$id>(0);
                let mut out = s.serialize_struct(stringify!($ty), c.count())?;
                loop {
                    match c.next() {
                        $($i => out.serialize_field(stringify!($field), &self.$field)?,)+
                        8 => return out.end(),
                        _ => unreachable!(),
                    }
                }
            }
        }
    };
}
macro_rules! variants {
    ($($tag:literal => $name:ident($id:literal, $expected:literal, $short:literal, $($i:literal => $field:ident),+))+) => {
        const VARIANTS: &[&str] = &[$(stringify!($name)),+];
        $(reader!($id, WakeOutcome, WakeOutcome::$name, $expected, $short, $($i => $field),+);)+
        impl<'de> Visitor<'de> for Read<5> {
            type Value = WakeOutcome;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("enum WakeOutcome")
            }
            fn visit_enum<A: EnumAccess<'de>>(self, input: A) -> Result<WakeOutcome, A::Error> {
                let (action, variant) = input.variant_seed(Cursor::<5>(0))?;
                match action {
                    $($tag => variant.struct_variant(Read::<$id>::FIELDS, Read::<$id>),)+
                    _ => unreachable!(),
                }
            }
        }
        impl<'de> Deserialize<'de> for WakeOutcome {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                d.deserialize_enum("WakeOutcome", VARIANTS, Read::<5>)
            }
        }
        impl Serialize for WakeOutcome {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                match self {
                    $(Self::$name { $($field),+ } => {
                        let index=Cursor::<5>(0).request(2, 0, stringify!($name).as_bytes()).checked_sub(1).unwrap();
                        let mut c = Cursor::<$id>(0);
                        let mut out = s.serialize_struct_variant("WakeOutcome", index, VARIANTS[index as usize], c.count())?;
                        loop {
                            match c.next() {
                                $($i => out.serialize_field(stringify!($field), $field)?,)+
                                8 => return out.end(),
                                _ => unreachable!(),
                            }
                        }
                    },)+
                }
            }
        }
    };
}
include!("fields.rs");
